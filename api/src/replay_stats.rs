use axum::{
    Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Response,
    routing::get,
};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, FromRow};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    ApiError, AppState, ErrorBody, public,
    stats::{max_rank, min_stars, version},
};

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReplayStatsQuery {
    #[param(example = "all")]
    pub version: Option<String>,
    #[serde(rename = "minStars")]
    #[param(minimum = 0, example = 30)]
    pub min_stars: Option<i32>,
    #[serde(rename = "maxRank")]
    #[param(minimum = 100, maximum = 1000, example = 500)]
    pub max_rank: Option<i32>,
    #[param(example = "en")]
    pub lang: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct CardReplayStats {
    pub games: i64,
    pub tox: Vec<ToxStats>,
    pub talents: Vec<TalentStats>,
    pub damage: DamageStats,
}

#[derive(Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ToxStats {
    pub tox: Uuid,
    #[sqlx(skip)]
    pub name: Option<String>,
    #[sqlx(skip)]
    pub rarity: Option<String>,
    #[sqlx(skip)]
    pub image: bool,
    pub games: i64,
    pub wins: i64,
    pub buy_rate: f64,
    pub win_rate: Option<f64>,
    pub win_score: Option<f64>,
    #[sqlx(skip)]
    pub turns: Vec<TurnStats>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TurnStats {
    pub from: i32,
    pub to: Option<i32>,
    pub games: i64,
    pub wins: i64,
    pub win_rate: Option<f64>,
    pub win_score: Option<f64>,
}

const TURN_CUTS: [i32; 2] = [5, 10];

#[derive(FromRow)]
struct TurnRow {
    tox: Uuid,
    bucket: i32,
    games: i64,
    wins: i64,
    win_rate: Option<f64>,
    win_score: Option<f64>,
}

#[derive(Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TalentStats {
    pub talent: String,
    #[sqlx(skip)]
    pub name: Option<String>,
    pub games: i64,
    pub wins: i64,
    pub pick_rate: f64,
    pub win_rate: Option<f64>,
    pub win_score: Option<f64>,
}

#[derive(Serialize, ToSchema, FromRow)]
pub struct DamageStats {
    pub games: i64,
    pub done: Option<f64>,
    pub taken: Option<f64>,
}

const FILTER: &str = "($1::text IS NULL OR r.app_version = $1) AND ($2::int IS NULL OR r.stars >= $2)
    AND ($3::int IS NULL OR r.rank <= $3)";

const RATES: &str = "count(*) AS games, count(*) FILTER (WHERE t.win) AS wins,
    win_rate(count(*), count(*) FILTER (WHERE t.win)) AS win_rate,
    win_score(count(*), count(*) FILTER (WHERE t.win)) AS win_score";

#[utoipa::path(get, path = "/api/stats/cards/{id}/replay", tag = "stats",
    params(("id" = Uuid, Path, description = "Card UUID"), ReplayStatsQuery),
    responses((status = 200, body = CardReplayStats,
        description = "From the decoded replays of ranked human matches, not disputed, no mirror. Base: the seats \
            whose deck has the card and that have replay events; games is their count. tox: each Tox bought on \
            this card, games = the base seats with 1 buy or more, buyRate = games / base. turns: the same seats in 3 \
            buckets by the turn of their first buy of this Tox on this card (turns 1 to 5, 6 to 10, 11 and more; \
            to is null for the last bucket). Each seat counts in 1 bucket. An empty bucket has games 0. talents: base = the seats \
            with talent data (a replay of their own player, or a replay with the end message of the match); each \
            talent id picked on this card, pickRate = games / base. \
            name is in lang (default en). Both lists are sorted by winScore, games, descending, then id. damage: \
            the mean damage done and taken by this card, null at 0 games."),
        (status = 400, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn card_replay(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Query(q): Query<ReplayStatsQuery>,
) -> Result<Response, ApiError> {
    let version = version(&s, q.version.as_deref())?;
    let stars = min_stars(q.min_stars)?;
    let top = max_rank(q.max_rank)?;
    if s.catalog.element(&id).is_none() {
        return Err(ApiError::new(StatusCode::NOT_FOUND, "unknown card"));
    }
    let lang = q.lang.as_deref().unwrap_or("en");
    let base = format!(
        "WITH b AS (
             SELECT r.game_uid, r.seat, r.win, r.app_version,
                 s.own OR EXISTS (SELECT 1 FROM game_ends g WHERE g.game_uid = r.game_uid AND g.seat = r.seat)
                     AS talents
             FROM deck_results r JOIN match_event_sources s ON s.game_uid = r.game_uid AND s.seat = r.seat
             WHERE {FILTER} AND $4 = ANY(r.deck_key)
         )"
    );
    let (games, damage_games, done, taken): (i64, i64, Option<f64>, Option<f64>) =
        sqlx::query_as(AssertSqlSafe(format!(
            "{base} SELECT count(*), count(d.card), avg(d.done)::float8, avg(d.taken)::float8 FROM b
             LEFT JOIN card_damage d ON d.game_uid = b.game_uid AND d.seat = b.seat AND d.card = $4"
        )))
        .bind(&version)
        .bind(stars)
        .bind(top)
        .bind(id)
        .fetch_one(&s.db)
        .await?;
    let damage = DamageStats { games: damage_games, done, taken };
    let buys = format!(
        "{base}, t AS (SELECT b.game_uid, b.seat, b.win, x.tox, min(x.turn) AS turn FROM b
             JOIN shop_buys x ON x.game_uid = b.game_uid AND x.seat = b.seat AND x.card = $4
             GROUP BY b.game_uid, b.seat, b.win, x.tox)"
    );
    let mut tox: Vec<ToxStats> = sqlx::query_as(AssertSqlSafe(format!(
        "{buys}, n AS (SELECT count(*) AS n FROM b)
         SELECT t.tox, {RATES}, count(*)::float8 / n.n AS buy_rate
         FROM t CROSS JOIN n GROUP BY t.tox, n.n ORDER BY win_score DESC, games DESC, t.tox"
    )))
    .bind(&version)
    .bind(stars)
    .bind(top)
    .bind(id)
    .fetch_all(&s.db)
    .await?;
    let turns: Vec<TurnRow> = sqlx::query_as(AssertSqlSafe(format!(
        "{buys} SELECT t.tox, width_bucket(t.turn, $5::int[]) AS bucket, {RATES} FROM t GROUP BY 1, 2"
    )))
    .bind(&version)
    .bind(stars)
    .bind(top)
    .bind(id)
    .bind(TURN_CUTS.map(|c| c + 1))
    .fetch_all(&s.db)
    .await?;
    for t in &mut tox {
        if let Some(face) = s.catalog.tox(&t.tox.to_string(), lang) {
            (t.name, t.rarity, t.image) = (Some(face.name), face.rarity, face.image);
        }
        t.turns = (0..=TURN_CUTS.len())
            .map(|i| {
                let row = turns.iter().find(|r| r.tox == t.tox && r.bucket as usize == i);
                TurnStats {
                    from: i.checked_sub(1).map_or(1, |p| TURN_CUTS[p] + 1),
                    to: TURN_CUTS.get(i).copied(),
                    games: row.map_or(0, |r| r.games),
                    wins: row.map_or(0, |r| r.wins),
                    win_rate: row.and_then(|r| r.win_rate),
                    win_score: row.and_then(|r| r.win_score),
                }
            })
            .collect();
    }
    let (versions, slots, talent_ids) = s.catalog.talent_slots(&id);
    let mut talents: Vec<TalentStats> = sqlx::query_as(AssertSqlSafe(format!(
        "{base}, n AS (SELECT count(*) AS n FROM b WHERE talents),
         k AS (SELECT * FROM unnest($5::text[], $6::smallint[], $7::text[]) AS k (app_version, talent, id)),
         t AS (SELECT k.id, b.win FROM b
             JOIN talent_picks p ON p.game_uid = b.game_uid AND p.seat = b.seat AND p.card = $4
             JOIN k ON k.talent = p.talent
                 AND k.app_version = CASE WHEN b.app_version = ANY($5) THEN b.app_version ELSE $8 END
             WHERE b.talents)
         SELECT t.id AS talent, {RATES}, count(*)::float8 / n.n AS pick_rate
         FROM t CROSS JOIN n GROUP BY t.id, n.n ORDER BY win_score DESC, games DESC, t.id"
    )))
    .bind(&version)
    .bind(stars)
    .bind(top)
    .bind(id)
    .bind(&versions)
    .bind(&slots)
    .bind(&talent_ids)
    .bind(s.catalog.latest())
    .fetch_all(&s.db)
    .await?;
    for t in &mut talents {
        t.name = s.catalog.talent_name(&t.talent, lang);
    }
    Ok(public(CardReplayStats { games, tox, talents, damage }))
}

#[derive(Serialize, ToSchema)]
pub struct ToxShop {
    pub games: i64,
    pub tox: Vec<ToxShopStats>,
}

#[derive(Serialize, ToSchema, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ToxShopStats {
    pub tox: Uuid,
    #[sqlx(skip)]
    pub name: Option<String>,
    #[sqlx(skip)]
    pub rarity: Option<String>,
    #[sqlx(skip)]
    pub image: bool,
    pub offered: i64,
    pub bought: i64,
    pub pick_rate: f64,
    pub bought_games: i64,
    pub bought_win_rate: Option<f64>,
    pub bought_win_score: Option<f64>,
    pub skipped_games: i64,
    pub skipped_win_rate: Option<f64>,
    pub banned: i64,
    pub ban_rate: f64,
}

#[utoipa::path(get, path = "/api/stats/tox", tag = "stats", params(ReplayStatsQuery),
    responses((status = 200, body = ToxShop,
        description = "From the shop windows in the end message of decoded replays of ranked human matches, not \
            disputed, no mirror. games: the seats with shop window data. tox: 1 row for each catalog Tox id in an \
            offer. \
            offered: the shop windows that offered it; bought: the windows where the player bought it; pickRate = \
            bought / offered. boughtGames: the seats that bought it 1 time or more, with boughtWinRate and \
            boughtWinScore (Wilson lower bound). skippedGames: the seats that saw it in an offer and did not buy it, \
            with skippedWinRate. banned: the seats that banned it (the id of the ban; a ban removes all the rarities \
            of a Tox); banRate = banned / games. name is in lang (default en). Sorted by boughtWinScore descending, \
            offered descending, then id."),
        (status = 400, body = ErrorBody)))]
pub async fn tox_stats(State(s): State<AppState>, Query(q): Query<ReplayStatsQuery>) -> Result<Response, ApiError> {
    let version = version(&s, q.version.as_deref())?;
    let stars = min_stars(q.min_stars)?;
    let top = max_rank(q.max_rank)?;
    let lang = q.lang.as_deref().unwrap_or("en");
    let base = format!(
        "WITH b AS (
             SELECT r.game_uid, r.seat, r.win FROM deck_results r
             WHERE {FILTER} AND EXISTS (SELECT 1 FROM shop_windows w WHERE w.game_uid = r.game_uid AND w.seat = r.seat)
         )"
    );
    let games: i64 = sqlx::query_scalar(AssertSqlSafe(format!("{base} SELECT count(*) FROM b")))
        .bind(&version)
        .bind(stars)
        .bind(top)
        .fetch_one(&s.db)
        .await?;
    let mut tox: Vec<ToxShopStats> = sqlx::query_as(AssertSqlSafe(format!(
        "{base},
         o AS (
             SELECT b.game_uid, b.seat, b.win, x.tox, bool_or(w.action = 'b' AND w.bought + 1 = x.i) AS bought
             FROM b JOIN shop_windows w ON w.game_uid = b.game_uid AND w.seat = b.seat
             CROSS JOIN LATERAL unnest(w.offers) WITH ORDINALITY AS x (tox, i)
             WHERE x.tox = ANY($5)
             GROUP BY b.game_uid, b.seat, b.win, w.idx, x.tox
         ),
         p AS (
             SELECT tox, win, count(*) AS offered, count(*) FILTER (WHERE bought) AS bought
             FROM o GROUP BY tox, game_uid, seat, win
         ),
         t AS (
             SELECT tox, sum(offered)::bigint AS offered, sum(bought)::bigint AS bought,
                 count(*) FILTER (WHERE bought > 0) AS bought_games,
                 count(*) FILTER (WHERE bought > 0 AND win) AS bought_wins,
                 count(*) FILTER (WHERE bought = 0) AS skipped_games,
                 count(*) FILTER (WHERE bought = 0 AND win) AS skipped_wins
             FROM p GROUP BY tox
         ),
         x AS (
             SELECT w.banned AS tox, count(DISTINCT (b.game_uid, b.seat)) AS banned
             FROM b JOIN shop_windows w ON w.game_uid = b.game_uid AND w.seat = b.seat
             WHERE w.banned = ANY($5) GROUP BY w.banned
         )
         SELECT t.tox, t.offered, t.bought, t.bought::float8 / t.offered AS pick_rate, t.bought_games,
             win_rate(t.bought_games, t.bought_wins) AS bought_win_rate,
             win_score(t.bought_games, t.bought_wins) AS bought_win_score, t.skipped_games,
             win_rate(t.skipped_games, t.skipped_wins) AS skipped_win_rate,
             COALESCE(x.banned, 0) AS banned, COALESCE(x.banned, 0)::float8 / $4 AS ban_rate
         FROM t LEFT JOIN x USING (tox)
         ORDER BY bought_win_score DESC NULLS LAST, t.offered DESC, t.tox"
    )))
    .bind(&version)
    .bind(stars)
    .bind(top)
    .bind(games as f64)
    .bind(s.catalog.known_tox())
    .fetch_all(&s.db)
    .await?;
    for t in &mut tox {
        if let Some(face) = s.catalog.tox(&t.tox.to_string(), lang) {
            (t.name, t.rarity, t.image) = (Some(face.name), face.rarity, face.image);
        }
    }
    Ok(public(ToxShop { games, tox }))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/stats/cards/{id}/replay", get(card_replay)).route("/api/stats/tox", get(tox_stats))
}
