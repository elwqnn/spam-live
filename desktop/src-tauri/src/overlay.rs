use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use reqwest::Url;
use serde::{Deserialize, Serialize};

use crate::uploader::{LogTail, account_dirs};

pub const RECAP: Duration = Duration::from_secs(15);
pub const SILENCE: Duration = Duration::from_secs(30 * 60);
pub const RETRY: Duration = Duration::from_secs(60);
pub const BRACKETS: [i64; 7] = [0, 15, 30, 45, 60, 75, 90];
pub const MIN_GAMES: i64 = 30;
const TOP_TOX: usize = 3;

const PLAY: &str = "[Play]</color> Game launched ";
const MATCHED: &str = "[Matchmaker]</color> OnMatchStarted : ";
const CLIENT: &str = "[GameClient]</color> ";

#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    Launched { id: String, ranked: bool },
    Matched { stars: Option<i64> },
    Draft,
    Start,
    End,
    Reward(Reward),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Reward {
    pub win: bool,
    pub stars: i64,
    pub delta: i64,
}

pub fn parse(line: &str) -> Option<Line> {
    let line = line.trim_end();
    if let Some(at) = line.find(PLAY) {
        let mut words = line[at + PLAY.len()..].split_whitespace();
        let id = words.next().filter(|w| w.starts_with("match-"))?;
        let ranked = words.last()?.eq_ignore_ascii_case("ranked");
        return Some(Line::Launched { id: id.to_string(), ranked });
    }
    if let Some(at) = line.find(MATCHED) {
        #[derive(Deserialize)]
        struct Me {
            stars: Option<i64>,
        }
        #[derive(Deserialize)]
        struct Started {
            me: Me,
        }
        let list: Vec<Started> = serde_json::from_str(&line[at + MATCHED.len()..]).ok()?;
        return Some(Line::Matched { stars: list.first()?.me.stars.filter(|s| *s >= 0) });
    }
    let rest = &line[line.find(CLIENT)? + CLIENT.len()..];
    match rest {
        "OnGameDraftTalentStart" => Some(Line::Draft),
        "OnGameStart" => Some(Line::Start),
        "OnGameEnd" => Some(Line::End),
        _ if rest.starts_with('{') => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Json {
                state: String,
                stars: i64,
                stars_delta: i64,
            }
            let json: Json = serde_json::from_str(rest).ok()?;
            let win = match json.state.as_str() {
                "Winner" => true,
                "Loser" => false,
                _ => return None,
            };
            Some(Line::Reward(Reward { win, stars: json.stars, delta: json.stars_delta }))
        }
        _ => None,
    }
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Hidden,
    Launched,
    Draft,
    Shop,
    Recap,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Session {
    pub wins: u32,
    pub losses: u32,
    pub net: i64,
    pub stars: Option<i64>,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recap {
    pub ranked: bool,
    pub win: Option<bool>,
    pub delta: Option<i64>,
    pub stars: Option<i64>,
}

#[derive(Default)]
pub struct Game {
    pub phase: Phase,
    pub stars: Option<i64>,
    pub session: Session,
    pub recap: Option<Recap>,
    pub dismissed: bool,
    ranked: bool,
    id: Option<String>,
    last: Option<SystemTime>,
    ended: Option<SystemTime>,
}

fn after(at: Option<SystemTime>, wait: Duration, now: SystemTime) -> bool {
    at.is_some_and(|at| now.duration_since(at).is_ok_and(|d| d >= wait))
}

impl Game {
    pub fn feed(&mut self, line: &str, at: SystemTime) {
        self.last = Some(at);
        let playing = matches!(self.phase, Phase::Launched | Phase::Draft | Phase::Shop);
        match parse(line) {
            Some(Line::Launched { id, ranked }) => {
                self.phase = Phase::Launched;
                self.ranked = ranked;
                self.id = Some(id);
                self.recap = None;
                self.ended = None;
                self.dismissed = false;
            }
            Some(Line::Matched { stars: Some(stars) }) => {
                self.stars = Some(stars);
                self.session.stars = Some(stars);
            }
            Some(Line::Draft) if self.phase == Phase::Launched => self.phase = Phase::Draft,
            Some(Line::Start) if playing => self.phase = Phase::Shop,
            Some(Line::End) if playing => {
                self.phase = Phase::Recap;
                self.ended = Some(at);
                self.recap = Some(Recap { ranked: self.ranked, win: None, delta: None, stars: None });
            }
            Some(Line::Reward(reward)) => {
                let Some(recap) = self.recap.as_mut().filter(|r| r.win.is_none()) else { return };
                recap.win = Some(reward.win);
                recap.delta = Some(reward.delta);
                recap.stars = Some(reward.stars);
                if self.ranked {
                    if reward.win {
                        self.session.wins += 1;
                    } else {
                        self.session.losses += 1;
                    }
                    self.session.net += reward.delta;
                    self.session.stars = Some(reward.stars);
                    self.stars = Some(reward.stars);
                }
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, now: SystemTime) {
        let over = self.phase == Phase::Recap && after(self.ended, RECAP, now);
        if over || self.phase != Phase::Hidden && after(self.last, SILENCE, now) {
            self.phase = Phase::Hidden;
        }
    }

    pub fn playing(&self) -> bool {
        matches!(self.phase, Phase::Launched | Phase::Draft | Phase::Shop)
    }
}

pub struct Batch {
    pub reset: bool,
    pub text: String,
    pub at: SystemTime,
    pub done: bool,
}

#[derive(Default)]
pub struct Reader {
    tail: LogTail,
    started: bool,
}

impl Reader {
    pub fn read(&mut self, path: &Path, now: SystemTime) -> io::Result<Batch> {
        let chunk = self.tail.lines(path)?;
        let at = if self.started { now } else { fs::metadata(path).and_then(|m| m.modified()).unwrap_or(now) };
        self.started |= chunk.done;
        Ok(Batch { reset: chunk.reset, text: String::from_utf8_lossy(&chunk.bytes).into_owned(), at, done: chunk.done })
    }
}

pub fn uuid(s: &str) -> bool {
    s.len() == 36
        && s.char_indices().all(|(i, c)| if [8, 13, 18, 23].contains(&i) { c == '-' } else { c.is_ascii_hexdigit() })
}

fn same(a: &[String], b: &[String]) -> bool {
    let sorted = |cards: &[String]| {
        let mut cards = cards.to_vec();
        cards.sort();
        cards
    };
    sorted(a) == sorted(b)
}

pub fn newest_index(folder: &Path) -> Option<PathBuf> {
    account_dirs(folder)
        .into_iter()
        .map(|dir| dir.join("index.json"))
        .max_by_key(|path| fs::metadata(path).and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH))
}

pub fn entries(bytes: &[u8]) -> Vec<(String, Vec<String>)> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Entry {
        #[serde(default)]
        my_cards: Option<Vec<String>>,
        #[serde(default)]
        end_utc: Option<String>,
    }
    let list: Vec<Entry> = serde_json::from_slice(bytes).unwrap_or_default();
    let mut list: Vec<_> = list
        .into_iter()
        .filter_map(|e| Some((e.end_utc.unwrap_or_default(), e.my_cards?)))
        .filter(|(_, cards)| cards.len() == 4 && cards.iter().all(|c| uuid(c)))
        .collect();
    list.sort_by(|a, b| b.0.cmp(&a.0));
    list
}

pub type Meta = (PathBuf, SystemTime, u64);

pub fn scan(folder: &Path, seen: &mut Option<Meta>) -> Option<Vec<(String, Vec<String>)>> {
    let path = newest_index(folder);
    let meta = path.as_ref().and_then(|p| {
        let m = fs::metadata(p).ok()?;
        Some((p.clone(), m.modified().unwrap_or(UNIX_EPOCH), m.len()))
    });
    if meta == *seen {
        return None;
    }
    *seen = meta;
    Some(path.and_then(|p| fs::read(p).ok()).map(|b| entries(&b)).unwrap_or_default())
}

#[derive(Default)]
pub struct Deck {
    pub newest: Option<(String, Vec<String>)>,
    pub choices: Vec<Vec<String>>,
    pub picked: Option<Vec<String>>,
}

impl Deck {
    pub fn update(&mut self, entries: Vec<(String, Vec<String>)>) {
        let newest = entries.first().cloned();
        if newest.as_ref().map(|n| &n.0) != self.newest.as_ref().map(|n| &n.0) {
            if let (Some(picked), Some((_, cards))) = (&self.picked, &newest)
                && !same(picked, cards)
            {
                self.picked = None;
            }
            self.newest = newest;
        }
        let mut seen = Vec::<Vec<String>>::new();
        self.choices = entries
            .into_iter()
            .map(|(_, cards)| cards)
            .filter(|cards| {
                let new = !seen.iter().any(|s| same(s, cards));
                if new {
                    seen.push(cards.clone());
                }
                new
            })
            .collect();
    }

    pub fn current(&self) -> Option<&[String]> {
        self.picked.as_deref().or(self.newest.as_ref().map(|n| n.1.as_slice()))
    }
}

pub fn bracket(stars: Option<i64>) -> Option<i64> {
    let stars = stars?;
    BRACKETS.iter().rev().copied().find(|&b| b <= stars)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiStats {
    games: i64,
    tox: Vec<ApiTox>,
    talents: Vec<ApiTalent>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiTox {
    tox: String,
    name: Option<String>,
    rarity: Option<String>,
    image: bool,
    games: i64,
    buy_rate: f64,
    win_rate: Option<f64>,
    win_score: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiTalent {
    talent: String,
    name: Option<String>,
    games: i64,
    pick_rate: f64,
    win_rate: Option<f64>,
    win_score: Option<f64>,
}

#[derive(Deserialize)]
pub struct ApiCard {
    id: String,
    name: Option<String>,
    element: Option<String>,
}

#[derive(Deserialize)]
pub struct ApiTop {
    cards: Vec<String>,
    deck: Option<ApiSaved>,
}

#[derive(Deserialize)]
struct ApiSaved {
    name: String,
}

pub fn level(min: Option<i64>, mut get: impl FnMut(Option<i64>) -> Option<ApiStats>) -> Option<(ApiStats, bool)> {
    let first = get(min)?;
    if min.is_some() && first.games < MIN_GAMES {
        return get(None).map(|all| (all, true)).or(Some((first, false)));
    }
    Some((first, min.is_none()))
}

pub fn stats_url(site: &str, card: &str, min: Option<i64>, lang: &str) -> Option<Url> {
    if !uuid(card) {
        return None;
    }
    let mut url = Url::parse(&format!("{site}/api/stats/cards/{card}/replay")).ok()?;
    url.query_pairs_mut().append_pair("lang", lang);
    if let Some(min) = min {
        url.query_pairs_mut().append_pair("minStars", &min.to_string());
    }
    Some(url)
}

pub fn cards_url(site: &str, lang: &str) -> Option<Url> {
    let mut url = Url::parse(&format!("{site}/api/cards")).ok()?;
    url.query_pairs_mut().append_pair("lang", lang);
    Some(url)
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct Blocks {
    pub deck: bool,
    pub session: bool,
    pub recap: bool,
    pub shop: bool,
    pub draft: bool,
}

impl Default for Blocks {
    fn default() -> Self {
        Self { deck: true, session: true, recap: true, shop: false, draft: false }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct Options {
    pub enabled: bool,
    pub obs: bool,
    pub blocks: Blocks,
}

impl Default for Options {
    fn default() -> Self {
        Self { enabled: true, obs: false, blocks: Blocks::default() }
    }
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub id: String,
    pub name: Option<String>,
    pub rarity: Option<String>,
    pub image: Option<String>,
    pub games: i64,
    pub rate: f64,
    pub win_rate: Option<f64>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Stats {
    pub games: i64,
    pub all: bool,
    pub talents: Vec<Row>,
    pub tox: Vec<Row>,
}

fn by_score<T>(rows: &mut [T], key: impl Fn(&T) -> (Option<f64>, i64)) {
    rows.sort_by(|a, b| {
        let ((sa, ga), (sb, gb)) = (key(a), key(b));
        sb.unwrap_or(f64::NEG_INFINITY).total_cmp(&sa.unwrap_or(f64::NEG_INFINITY)).then(gb.cmp(&ga))
    });
}

impl ApiStats {
    pub fn into_stats(mut self, all: bool, site: &str) -> Stats {
        by_score(&mut self.tox, |t| (t.win_score, t.games));
        by_score(&mut self.talents, |t| (t.win_score, t.games));
        let tox = self
            .tox
            .into_iter()
            .take(TOP_TOX)
            .map(|t| Row {
                image: (t.image && uuid(&t.tox)).then(|| format!("{site}/art/tox/{}.webp", t.tox)),
                id: t.tox,
                name: t.name,
                rarity: t.rarity,
                games: t.games,
                rate: t.buy_rate,
                win_rate: t.win_rate,
            })
            .collect();
        let talents = self
            .talents
            .into_iter()
            .map(|t| Row {
                id: t.talent,
                name: t.name,
                rarity: None,
                image: None,
                games: t.games,
                rate: t.pick_rate,
                win_rate: t.win_rate,
            })
            .collect();
        Stats { games: self.games, all, talents, tox }
    }
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Card {
    pub id: String,
    pub name: Option<String>,
    pub element: Option<String>,
    pub image: String,
    pub stats: Option<Stats>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Choice {
    pub cards: Vec<Card>,
    pub name: Option<String>,
    pub current: bool,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct State {
    pub phase: Phase,
    pub interactive: bool,
    pub dismissed: bool,
    pub lang: String,
    pub blocks: Blocks,
    pub deck: Option<Vec<Card>>,
    pub recap: Option<Recap>,
    pub session: Session,
}

pub struct Name {
    name: Option<String>,
    element: Option<String>,
}

pub fn names(cards: Vec<ApiCard>) -> HashMap<String, Name> {
    cards.into_iter().map(|c| (c.id, Name { name: c.name, element: c.element })).collect()
}

pub type Key = (String, Option<i64>, String);

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Want {
    pub window: bool,
    pub interactive: bool,
    pub hotkey: bool,
}

pub enum Job {
    Names(String),
    Stats(Key),
}

#[derive(Default)]
pub struct Live {
    pub game: Game,
    pub deck: Deck,
    pub options: Options,
    pub interactive: bool,
    pub lang: String,
    pub names: HashMap<String, Result<HashMap<String, Name>, SystemTime>>,
    pub stats: HashMap<Key, Result<Stats, SystemTime>>,
    pub sent: Option<State>,
    pub json: Vec<u8>,
}

fn due<T>(entry: Option<&Result<T, SystemTime>>, now: SystemTime) -> bool {
    match entry {
        None => true,
        Some(Ok(_)) => false,
        Some(Err(at)) => after(Some(*at), RETRY, now),
    }
}

impl Live {
    pub fn lang(&self) -> &str {
        if self.lang.is_empty() { "en" } else { &self.lang }
    }

    pub fn want(&self) -> Want {
        let on = self.options.enabled;
        let active = self.game.phase != Phase::Hidden;
        Want {
            window: on && (self.interactive || active && !self.game.dismissed),
            interactive: on && self.interactive,
            hotkey: on && (self.interactive || active),
        }
    }

    pub fn tick(&mut self, now: SystemTime) {
        self.game.tick(now);
        self.interactive &= self.game.phase != Phase::Hidden;
    }

    pub fn apply(&mut self, batch: Batch) {
        if batch.reset {
            self.game = Game::default();
            self.stats.clear();
        }
        for line in batch.text.lines() {
            self.game.feed(line, batch.at);
        }
    }

    fn key(&self, card: &str) -> Key {
        (card.to_string(), bracket(self.game.stars), self.lang().to_string())
    }

    pub fn job(&self, now: SystemTime) -> Option<Job> {
        if !self.options.enabled && !self.options.obs {
            return None;
        }
        let cards = self.deck.current()?;
        if due(self.names.get(self.lang()), now) {
            return Some(Job::Names(self.lang().to_string()));
        }
        if !self.game.playing() {
            return None;
        }
        cards.iter().map(|c| self.key(c)).find(|k| due(self.stats.get(k), now)).map(Job::Stats)
    }

    pub fn card(&self, id: &str, site: &str) -> Card {
        let name = self.names.get(self.lang()).and_then(|n| n.as_ref().ok()).and_then(|n| n.get(id));
        Card {
            id: id.to_string(),
            name: name.and_then(|n| n.name.clone()),
            element: name.and_then(|n| n.element.clone()),
            image: format!("{site}/art/thumb/{id}.webp"),
            stats: None,
        }
    }

    pub fn state(&self, site: &str) -> State {
        let deck = self.deck.current().map(|cards| {
            cards
                .iter()
                .map(|id| Card {
                    stats: self.stats.get(&self.key(id)).and_then(|s| s.as_ref().ok()).cloned(),
                    ..self.card(id, site)
                })
                .collect()
        });
        State {
            phase: self.game.phase,
            interactive: self.interactive,
            dismissed: self.game.dismissed,
            lang: self.lang().to_string(),
            blocks: self.options.blocks,
            deck,
            recap: self.game.recap.filter(|_| self.game.phase == Phase::Recap),
            session: self.game.session,
        }
    }

    pub fn choices(&self, top: Vec<ApiTop>, site: &str) -> Vec<Choice> {
        let current = self.deck.current();
        let mut list: Vec<(Vec<String>, Option<String>)> =
            self.deck.choices.iter().map(|c| (c.clone(), None)).collect();
        for top in top {
            if top.cards.len() != 4 || !top.cards.iter().all(|c| uuid(c)) {
                continue;
            }
            let name = top.deck.map(|d| d.name);
            match list.iter_mut().find(|(cards, _)| same(cards, &top.cards)) {
                Some(found) => found.1 = found.1.take().or(name),
                None => list.push((top.cards, name)),
            }
        }
        if let Some(current) = current
            && !list.iter().any(|(cards, _)| same(cards, current))
        {
            list.insert(0, (current.to_vec(), None));
        }
        list.into_iter()
            .map(|(cards, name)| Choice {
                current: current.is_some_and(|c| same(c, &cards)),
                cards: cards.iter().map(|id| self.card(id, site)).collect(),
                name,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;

    use super::*;

    const A: &str = "00000000-0000-4000-8000-00000000000a";
    const B: &str = "00000000-0000-4000-8000-00000000000b";
    const C: &str = "00000000-0000-4000-8000-00000000000c";
    const D: &str = "00000000-0000-4000-8000-00000000000d";
    const E: &str = "00000000-0000-4000-8000-00000000000e";
    const SITE: &str = "http://site.test";

    fn launch(mode: &str) -> String {
        format!("<color=#FF6D00>[Play]</color> Game launched match-1 host.test {mode}\r")
    }

    fn matched(stars: i64) -> String {
        let player = |name: &str, stars: i64| {
            format!(
                r#"{{"username":"{name}","avatar":"a","stars":{stars},"rank":5,"equipedBannerId":"b","equipedBadgeIds":[],"tournamentWins":0}}"#
            )
        };
        format!(
            r#"<color=#2962FF>[Matchmaker]</color> OnMatchStarted : [{{"matchId":"match-1","ticket":"TICKET-SECRET","opponent":{},"me":{},"match_uid":null,"team_id":0,"ally":null}}]"#,
            player("OpponentSecret", 50),
            player("PlayerSecret", stars)
        )
    }

    fn client(text: &str) -> String {
        format!("<color=#1565C0>[GameClient]</color> {text}")
    }

    fn reward(state: &str, stars: i64, delta: i64) -> String {
        client(&format!(
            r#"{{"userId":"ACCOUNT-SECRET","userName":"PlayerSecret","xp":1,"xpDelta":1,"free_money":0,"haveOrbs":false,"orbs":null,"state":"{state}","level":3,"xpToLvlUp":9,"elo":0,"lastMatch":"m","stars":{stars},"starsDelta":{delta}}}"#
        ))
    }

    fn ranked(state: &str, stars: i64, delta: i64) -> Vec<String> {
        vec![
            matched(stars - delta),
            launch("Ranked"),
            client("OnGameDraftTalentStart"),
            client("OnGameStart"),
            "<color=#FF9800>[GameCtrl]</color> OnGameStart".into(),
            client("OnGameEnd"),
            reward(state, stars, delta),
        ]
    }

    fn at(secs: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(1_000_000 + secs)
    }

    fn feed(game: &mut Game, lines: &[String], secs: u64) {
        for line in lines {
            game.feed(line, at(secs));
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("spam-live-overlay-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn index(entries: &[(&str, [&str; 4])]) -> String {
        let list: Vec<_> = entries
            .iter()
            .map(|(end, cards)| {
                serde_json::json!({ "MyCards": cards, "EndUtc": end, "OpponentName": "OpponentSecret", "AccountId": "ACCOUNT-SECRET" })
            })
            .collect();
        serde_json::to_string(&list).unwrap()
    }

    fn api(games: i64) -> ApiStats {
        ApiStats { games, tox: Vec::new(), talents: Vec::new() }
    }

    #[test]
    fn parses_the_markers() {
        assert_eq!(parse(&launch("Ranked")), Some(Line::Launched { id: "match-1".into(), ranked: true }));
        assert_eq!(parse(&launch("friend")), Some(Line::Launched { id: "match-1".into(), ranked: false }));
        assert_eq!(parse(&matched(31)), Some(Line::Matched { stars: Some(31) }));
        assert_eq!(parse(&client("OnGameDraftTalentStart")), Some(Line::Draft));
        assert_eq!(parse(&client("OnGameStart")), Some(Line::Start));
        assert_eq!(parse(&client("OnGameEnd")), Some(Line::End));
        assert_eq!(parse(&reward("Winner", 32, 1)), Some(Line::Reward(Reward { win: true, stars: 32, delta: 1 })));
        assert_eq!(parse(&reward("Loser", 30, -1)), Some(Line::Reward(Reward { win: false, stars: 30, delta: -1 })));
        for line in [
            "<color=#FF9800>[GameCtrl]</color> OnGameStart".to_string(),
            client("OnGameStartSomething"),
            client("Client resign"),
            client(r#"{"state":"Draw","stars":1,"starsDelta":0}"#),
            client(r#"{"other":1}"#),
            "[Play]</color> Game launched".into(),
            "Sending decks to server: {}".into(),
            String::new(),
        ] {
            assert_eq!(parse(&line), None, "{line}");
        }
    }

    #[test]
    fn follows_the_phases() {
        let lines = ranked("Winner", 32, 1);
        let mut game = Game::default();
        let phases: Vec<Phase> = lines
            .iter()
            .map(|line| {
                game.feed(line, at(0));
                game.phase
            })
            .collect();
        let (h, l, d, s, r) = (Phase::Hidden, Phase::Launched, Phase::Draft, Phase::Shop, Phase::Recap);
        assert_eq!(phases, [h, l, d, s, s, r, r]);
        assert_eq!(game.recap, Some(Recap { ranked: true, win: Some(true), delta: Some(1), stars: Some(32) }));
        assert_eq!(game.session, Session { wins: 1, losses: 0, net: 1, stars: Some(32) });
        game.tick(at(14));
        assert_eq!(game.phase, r);
        game.tick(at(15));
        assert_eq!(game.phase, h);
    }

    #[test]
    fn reads_the_reward() {
        let mut game = Game::default();
        feed(&mut game, &ranked("Loser", 30, -1), 0);
        assert_eq!(game.recap, Some(Recap { ranked: true, win: Some(false), delta: Some(-1), stars: Some(30) }));
        feed(&mut game, &[reward("Winner", 40, 3)], 1);
        assert_eq!(game.recap.unwrap().win, Some(false));
        assert_eq!(game.session, Session { wins: 0, losses: 1, net: -1, stars: Some(30) });
        assert_eq!(game.stars, Some(30));
    }

    #[test]
    fn a_resign_ends_the_match() {
        let mut game = Game::default();
        let lines = [
            matched(20),
            launch("Ranked"),
            client("OnGameDraftTalentStart"),
            client("Client resign"),
            client("OnGameEnd"),
            reward("Loser", 19, -1),
        ];
        feed(&mut game, &lines, 0);
        assert_eq!(game.phase, Phase::Recap);
        assert_eq!(game.recap.unwrap().win, Some(false));
        assert_eq!(game.session.losses, 1);
    }

    #[test]
    fn friend_matches_do_not_count() {
        let mut game = Game::default();
        feed(&mut game, &ranked("Winner", 21, 1), 0);
        let friend = [
            launch("friend"),
            client("OnGameStart"),
            client("Client resign"),
            client("OnGameEnd"),
            reward("Loser", 21, 0),
        ];
        feed(&mut game, &friend, 100);
        assert_eq!(game.recap, Some(Recap { ranked: false, win: Some(false), delta: Some(0), stars: Some(21) }));
        assert_eq!(game.session, Session { wins: 1, losses: 0, net: 1, stars: Some(21) });
    }

    #[test]
    fn resets_the_phase() {
        let mut game = Game::default();
        feed(&mut game, &[launch("Ranked"), client("OnGameStart")], 0);
        game.dismissed = true;
        feed(&mut game, &[launch("Ranked")], 10);
        assert_eq!((game.phase, game.dismissed), (Phase::Launched, false));
        feed(&mut game, &[client("OnGameEnd")], 20);
        game.tick(at(20) + SILENCE);
        assert_eq!(game.phase, Phase::Hidden);

        feed(&mut game, &[launch("Ranked"), client("OnGameStart")], 100);
        game.tick(at(100) + SILENCE - Duration::from_secs(1));
        assert_eq!(game.phase, Phase::Shop);
        game.tick(at(100) + SILENCE);
        assert_eq!(game.phase, Phase::Hidden);
        feed(&mut game, &[client("OnGameDraftTalentStart"), client("OnGameEnd")], 200);
        assert_eq!(game.phase, Phase::Hidden);
    }

    #[test]
    fn a_shorter_file_resets_the_offset() {
        let dir = temp("reset");
        let path = dir.join("Player.log");
        let mut text = ranked("Winner", 21, 1).join("\n");
        text.push('\n');
        fs::write(&path, &text).unwrap();
        File::options().write(true).open(&path).unwrap().set_modified(SystemTime::now() - RECAP).unwrap();
        let mut reader = Reader::default();
        let mut live = Live::default();
        live.apply(reader.read(&path, SystemTime::now()).unwrap());
        assert_eq!(live.game.session.wins, 1);
        live.game.tick(SystemTime::now());
        assert_eq!(live.game.phase, Phase::Hidden);

        live.stats.insert((A.into(), None, "en".into()), Err(UNIX_EPOCH));
        fs::write(&path, format!("{}\n", launch("Ranked"))).unwrap();
        let batch = reader.read(&path, SystemTime::now()).unwrap();
        assert!(batch.reset);
        live.apply(batch);
        assert_eq!(live.game.session, Session::default());
        assert_eq!(live.game.phase, Phase::Launched);
        assert!(live.stats.is_empty());
        assert!(!reader.read(&path, SystemTime::now()).unwrap().reset);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn catches_up_with_the_file_time() {
        let dir = temp("catch-up");
        let path = dir.join("Player.log");
        let mut text = "x".repeat(1023);
        text.push('\n');
        let mut log = text.repeat(crate::uploader::MAX_READ as usize / 1024 + 10);
        for line in ranked("Winner", 21, 1) {
            log.push_str(&line);
            log.push('\n');
        }
        fs::write(&path, &log).unwrap();
        File::options().write(true).open(&path).unwrap().set_modified(SystemTime::now() - SILENCE * 2).unwrap();
        let mtime = fs::metadata(&path).unwrap().modified().unwrap();
        let (mut reader, mut live, now) = (Reader::default(), Live::default(), SystemTime::now());
        let mut chunks = 0;
        loop {
            let batch = reader.read(&path, now).unwrap();
            assert_eq!(batch.at, mtime);
            let done = batch.done;
            live.apply(batch);
            chunks += 1;
            if done {
                break;
            }
        }
        assert!(chunks > 1);
        live.tick(now);
        assert_eq!((live.game.phase, live.game.session.wins), (Phase::Hidden, 1));
        fs::write(&path, format!("{log}{}\n", launch("Ranked"))).unwrap();
        let batch = reader.read(&path, now).unwrap();
        assert_eq!((batch.at, batch.done), (now, true));
        live.apply(batch);
        live.tick(now);
        assert_eq!(live.game.phase, Phase::Launched);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_state_has_no_player_data() {
        let mut live = Live::default();
        feed(&mut live.game, &ranked("Winner", 32, 1), 0);
        live.deck.update(entries(index(&[("2026-11-02T10:00:00.0000000Z", [A, B, C, D])]).as_bytes()));
        live.names
            .insert("en".into(), Ok(names(vec![ApiCard { id: A.into(), name: Some("Ant".into()), element: None }])));
        let json = serde_json::to_string(&live.state(SITE)).unwrap();
        for key in ["username", "userId", "userName", "ticket", "Secret", "SECRET", "avatar", "OpponentName", "match-1"]
        {
            assert!(!json.contains(key), "{key} in {json}");
        }
        assert!(json.contains(r#""phase":"recap""#) && json.contains("Ant"), "{json}");
    }

    #[test]
    fn prefills_the_newest_entry() {
        let text = index(&[
            ("2026-11-02T10:00:00.0000000Z", [A, B, C, D]),
            ("2026-11-02T12:00:00.0000000Z", [E, B, C, D]),
            ("2026-11-02T11:00:00.0000000Z", [D, C, B, A]),
            ("2026-11-02T13:00:00.0000000Z", [A, B, C, "x"]),
        ]);
        let mut deck = Deck::default();
        deck.update(entries(text.as_bytes()));
        assert_eq!(deck.current(), Some([E, B, C, D].map(String::from).as_slice()));
        assert_eq!(
            deck.choices,
            vec![[E, B, C, D].map(String::from).to_vec(), [D, C, B, A].map(String::from).to_vec()]
        );
        assert!(entries(b"{}").is_empty() && entries(b"[{\"MyCards\":null}]").is_empty());

        let root = temp("index");
        let server = root.join("replays").join(crate::uploader::SERVER);
        for (name, age) in [(A, 100), (B, 10), (C, 50)] {
            let file = server.join(name).join("index.json");
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "[]").unwrap();
            File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(SystemTime::now() - Duration::from_secs(age))
                .unwrap();
        }
        assert_eq!(newest_index(&root), Some(server.join(B).join("index.json")));
        let mut seen = None;
        assert_eq!(scan(&root, &mut seen), Some(Vec::new()));
        assert_eq!(scan(&root, &mut seen), None);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn keeps_a_pick_until_a_new_replay_differs() {
        let one = |end: &str, cards: [&str; 4]| entries(index(&[(end, cards)]).as_bytes());
        let mut deck = Deck::default();
        deck.update(one("1", [A, B, C, D]));
        deck.picked = Some([E, B, C, D].map(String::from).to_vec());
        deck.update(one("1", [A, B, C, D]));
        assert_eq!(deck.current().unwrap()[0], E);
        deck.update(one("2", [B, C, D, E]));
        assert_eq!(deck.current().unwrap()[0], E);
        deck.update(one("3", [A, B, C, D]));
        assert_eq!(deck.picked, None);
        assert_eq!(deck.current().unwrap()[0], A);
    }

    #[test]
    fn picks_the_stats_level() {
        assert_eq!(bracket(None), None);
        assert_eq!(bracket(Some(-1)), None);
        assert_eq!(bracket(Some(0)), Some(0));
        assert_eq!(bracket(Some(14)), Some(0));
        assert_eq!(bracket(Some(32)), Some(30));
        assert_eq!(bracket(Some(90)), Some(90));
        assert_eq!(bracket(Some(400)), Some(90));
        let web = include_str!("../../../packages/ui/src/stars.ts");
        let list = web.split("STAR_BRACKETS = [").nth(1).and_then(|rest| rest.split(']').next()).unwrap();
        assert_eq!(list.split(", ").map(|n| n.parse::<i64>().unwrap()).collect::<Vec<_>>(), BRACKETS);

        let mut asked = Vec::new();
        let get = |games: i64| {
            move |min: Option<i64>| {
                Some(api(match min {
                    Some(_) => games,
                    None => 500,
                }))
            }
        };
        let (stats, all) = level(Some(30), get(30)).unwrap();
        assert_eq!((stats.games, all), (30, false));
        let (stats, all) = level(Some(30), get(29)).unwrap();
        assert_eq!((stats.games, all), (500, true));
        let (stats, all) = level(None, get(1)).unwrap();
        assert_eq!((stats.games, all), (500, true));
        let only = level(Some(30), |min| {
            asked.push(min);
            min.map(|_| api(3))
        })
        .unwrap();
        assert_eq!((only.0.games, only.1), (3, false));
        assert_eq!(asked, [Some(30), None]);
        assert!(level(Some(30), |_| None).is_none());

        assert_eq!(
            stats_url(SITE, A, Some(30), "fr").unwrap().as_str(),
            format!("{SITE}/api/stats/cards/{A}/replay?lang=fr&minStars=30")
        );
        assert!(stats_url(SITE, "../me", None, "en").is_none());
        assert_eq!(cards_url(SITE, "a&b").unwrap().as_str(), format!("{SITE}/api/cards?lang=a%26b"));
    }

    #[test]
    fn orders_the_rows_by_score() {
        let tox = |id: &str, score: Option<f64>, games: i64| ApiTox {
            tox: id.into(),
            name: None,
            rarity: Some("rarity-epic".into()),
            image: true,
            games,
            buy_rate: 0.5,
            win_rate: None,
            win_score: score,
        };
        let stats = ApiStats {
            games: 40,
            tox: vec![
                tox(A, None, 9),
                tox(B, Some(0.4), 1),
                tox(C, Some(0.6), 1),
                tox(D, Some(0.4), 5),
                tox("x", None, 1),
            ],
            talents: Vec::new(),
        }
        .into_stats(false, SITE);
        let ids: Vec<_> = stats.tox.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, [C, D, B]);
        assert_eq!(stats.tox[0].image.as_deref(), Some(format!("{SITE}/art/tox/{C}.webp").as_str()));
        assert_eq!(stats.tox[0].rarity.as_deref(), Some("rarity-epic"));
    }

    #[test]
    fn the_window_and_the_hotkey_follow_the_phase() {
        let want = |window, interactive, hotkey| Want { window, interactive, hotkey };
        let mut live = Live::default();
        assert_eq!(live.want(), Want::default());
        live.interactive = true;
        live.tick(at(0));
        assert_eq!(live.want(), Want::default());
        feed(&mut live.game, &[launch("Ranked")], 0);
        assert_eq!(live.want(), want(true, false, true));
        live.interactive = true;
        live.tick(at(0));
        assert_eq!(live.want(), want(true, true, true));
        live.interactive = false;
        live.game.dismissed = true;
        feed(&mut live.game, &[client("OnGameStart"), client("OnGameEnd")], 1);
        assert_eq!(live.want(), want(false, false, true));
        live.interactive = true;
        live.tick(at(1) + RECAP);
        assert_eq!((live.want(), live.interactive), (Want::default(), false));
        feed(&mut live.game, &[launch("friend")], 100);
        assert_eq!(live.want(), want(true, false, true));
        live.options.enabled = false;
        live.interactive = true;
        assert_eq!(live.want(), Want::default());
    }

    #[test]
    fn plans_the_fetches() {
        let now = at(0);
        let mut live = Live::default();
        assert!(live.job(now).is_none());
        live.deck.update(entries(index(&[("1", [A, B, C, D])]).as_bytes()));
        assert!(matches!(live.job(now), Some(Job::Names(lang)) if lang == "en"));
        live.names.insert("en".into(), Err(now));
        assert!(live.job(now).is_none());
        assert!(live.job(now + RETRY).is_some());
        live.names.insert("en".into(), Ok(HashMap::new()));
        assert!(live.job(now).is_none());
        feed(&mut live.game, &[matched(47), launch("Ranked")], 0);
        let Some(Job::Stats(key)) = live.job(now) else { panic!("no stats job") };
        assert_eq!(key, (A.to_string(), Some(45), "en".to_string()));
        for card in [A, B, C, D] {
            live.stats.insert((card.into(), Some(45), "en".into()), Ok(api(1).into_stats(false, SITE)));
        }
        assert!(live.job(now).is_none());
        live.options.enabled = false;
        live.stats.clear();
        assert!(live.job(now).is_none());
    }

    #[test]
    fn lists_the_deck_choices() {
        let mut live = Live::default();
        live.deck.update(entries(index(&[("2", [A, B, C, D]), ("1", [B, C, D, E])]).as_bytes()));
        let top = |cards: [&str; 4], name: Option<&str>| ApiTop {
            cards: cards.map(String::from).to_vec(),
            deck: name.map(|n| ApiSaved { name: n.into() }),
        };
        let list = live
            .choices(vec![top([E, D, C, B], Some("Mine")), top([A, C, D, E], None), top([A, A, A, "x"], None)], SITE);
        let summary: Vec<_> = list.iter().map(|c| (c.cards[0].id.as_str(), c.name.as_deref(), c.current)).collect();
        assert_eq!(summary, [(A, None, true), (B, Some("Mine"), false), (A, None, false)]);
        assert_eq!(list[0].cards[0].image, format!("{SITE}/art/thumb/{A}.webp"));
    }

    #[test]
    #[ignore = "needs samples/save/"]
    fn recaps_match_the_sample_replays() {
        let save = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/save");
        let mut recaps = HashMap::new();
        for name in ["Player-prev.log", "Player.log"] {
            let mut game = Game::default();
            let text = fs::read(save.join(name)).unwrap();
            for line in String::from_utf8_lossy(&text).lines() {
                game.feed(line, at(0));
                if matches!(parse(line), Some(Line::Reward(_))) {
                    recaps.insert(game.id.clone().unwrap(), game.recap.unwrap());
                }
            }
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Header {
            account_id: String,
            winner_id: String,
            loading: Option<Loading>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Loading {
            match_id: String,
        }
        let mut checked = 0;
        for dir in account_dirs(&save) {
            let list: Vec<Header> = serde_json::from_slice(&fs::read(dir.join("index.json")).unwrap()).unwrap();
            for (n, header) in list.iter().enumerate() {
                let Some(id) = header.loading.as_ref().map(|l| l.match_id.clone()) else { continue };
                if !dir.join(format!("{id}.srpl")).is_file() {
                    continue;
                }
                let recap = recaps.get(&id).unwrap_or_else(|| panic!("entry {n} has no recap"));
                assert_eq!(recap.win, Some(header.winner_id == header.account_id), "entry {n}");
                checked += 1;
            }
        }
        assert!(checked > 0);
    }
}
