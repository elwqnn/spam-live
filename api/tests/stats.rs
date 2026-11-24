mod common;

use api::catalog::Catalog;
use api::stats::{CardStats, Tier, rank};
use axum::http::StatusCode;
use common::*;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn k(n: u32) -> Uuid {
    format!("00000000-0000-4000-8000-{n:012}").parse().unwrap()
}

#[derive(Clone)]
struct M {
    version: &'static str,
    mode: i32,
    ai: bool,
    disputed: bool,
    seat0: Vec<Uuid>,
    seat1: Vec<Uuid>,
    winner: Option<i16>,
    days: i32,
    turns: i32,
    end: Option<String>,
    stars: [Option<i32>; 2],
    rank: [Option<i32>; 2],
}

fn m(seat0: &[Uuid], seat1: &[Uuid], winner: Option<i16>) -> M {
    M {
        version: "1.29",
        mode: 10,
        ai: false,
        disputed: false,
        seat0: seat0.to_vec(),
        seat1: seat1.to_vec(),
        winner,
        days: 0,
        turns: 10,
        end: None,
        stars: [None, None],
        rank: [None, None],
    }
}

async fn add(pool: &PgPool, n: &mut u64, m: M, times: usize) {
    for _ in 0..times {
        *n += 1;
        sqlx::query(
            "INSERT INTO matches (game_uid, app_version, game_mode, is_ai, start_utc, end_utc, duration_ms,
                 turn_count, seat0_cards, seat1_cards, winner_seat, is_draw, disputed, seat0_stars, seat1_stars,
                 seat0_rank, seat1_rank)
             SELECT $1, $2, $3, $4, e - interval '10 minutes', e, 600000, $11, $5, $6, $7, $8, $9, $13, $14, $15, $16
             FROM (SELECT coalesce($12::timestamptz, now() - make_interval(days => $10)) AS e) t",
        )
        .bind(format!("match-{n}"))
        .bind(m.version)
        .bind(m.mode)
        .bind(m.ai)
        .bind(&m.seat0)
        .bind(&m.seat1)
        .bind(m.winner)
        .bind(m.winner.is_none())
        .bind(m.disputed)
        .bind(m.days)
        .bind(m.turns)
        .bind(&m.end)
        .bind(m.stars[0])
        .bind(m.stars[1])
        .bind(m.rank[0])
        .bind(m.rank[1])
        .execute(pool)
        .await
        .unwrap();
    }
}

struct Decks {
    a: Vec<Uuid>,
    b: Vec<Uuid>,
    c: Vec<Uuid>,
}

async fn fixture(pool: &PgPool) -> Decks {
    let a = vec![k(1), k(2), k(3), k(4)];
    let b = vec![k(5), k(6), k(7), k(8)];
    let c = vec![k(1), k(5), k(9), k(10)];
    let n = &mut 0;
    add(pool, n, m(&a, &b, Some(0)), 7).await;
    add(pool, n, m(&a, &b, Some(1)), 4).await;
    add(pool, n, m(&a, &b, None), 1).await;
    add(pool, n, m(&b, &a, Some(0)), 3).await;
    add(pool, n, m(&b, &a, Some(1)), 5).await;
    add(pool, n, m(&c, &b, Some(0)), 2).await;
    add(pool, n, m(&c, &b, Some(1)), 1).await;
    add(pool, n, M { ai: true, ..m(&a, &c, Some(1)) }, 1).await;
    add(pool, n, M { mode: 40, ..m(&a, &c, Some(1)) }, 1).await;
    add(pool, n, M { disputed: true, ..m(&a, &c, Some(1)) }, 1).await;
    let reversed: Vec<Uuid> = a.iter().rev().copied().collect();
    add(pool, n, m(&a, &reversed, Some(0)), 1).await;
    add(pool, n, M { version: "1.27.0", ..m(&c, &a, Some(0)) }, 2).await;
    Decks { a, b, c }
}

fn wilson(games: i64, wins: i64) -> Option<f64> {
    let (n, w) = (games as f64, wins as f64);
    (games > 0).then(|| ((w + 1.9208 - 1.96 * (w * (n - w) / n + 0.9604).sqrt()) / (n + 3.8416)).max(0.0))
}

fn rounded(v: Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(rounded).collect()),
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| match v.as_f64() {
                    Some(f) if k == "winScore" || k == "behindWinScore" => (k, json!((f * 1e9).round())),
                    _ => (k, rounded(v)),
                })
                .collect(),
        ),
        v => v,
    }
}

fn row(cards: &[Uuid], games: i64, wins: i64, win_rate: Option<f64>) -> Value {
    json!({
        "cards": cards, "games": games, "wins": wins, "winRate": win_rate, "winScore": wilson(games, wins),
        "starsPerGame": null, "starsGames": 0
    })
}

fn key_stats(games: i64, wins: i64, win_rate: Option<f64>) -> Value {
    json!({
        "games": games, "wins": wins, "winRate": win_rate, "winScore": wilson(games, wins),
        "starsPerGame": null, "starsGames": 0, "firstGames": 0, "firstWinRate": null, "secondGames": 0,
        "secondWinRate": null, "hpGames": 0, "behindGames": 0, "behindWins": 0, "behindWinRate": null,
        "behindWinScore": null, "leadWins": 0, "leadWinShare": null
    })
}

fn card(id: Uuid, games: i64, wins: i64, win_rate: Option<f64>, total: f64, tier: Option<&str>) -> Value {
    json!({
        "card": id, "games": games, "wins": wins, "winRate": win_rate, "playRate": games as f64 / total,
        "winRateChange": null, "playRateChange": null,
        "adjustedWinRate": (wins as f64 + 15.0) / (games as f64 + 30.0), "tier": tier
    })
}

#[sqlx::test]
async fn deck_stats(pool: PgPool) {
    let d = fixture(&pool).await;
    let app = app(pool.clone());
    let res = send(&app, get("/api/stats/decks", "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    let current = rounded(json!([
        row(&d.a, 20, 12, Some(12.0 / 20.0)),
        row(&d.c, 3, 2, Some(2.0 / 3.0)),
        row(&d.b, 23, 8, Some(8.0 / 23.0)),
    ]));
    assert_eq!(rounded(res.body), current);
    assert_eq!(rounded(send(&app, get("/api/stats/decks?version=1.29&sort=winrate", "")).await.body), current);

    let by_games = send(&app, get("/api/stats/decks?sort=games", "")).await.body;
    let games: Vec<_> = by_games.as_array().unwrap().iter().map(|r| r["games"].as_i64().unwrap()).collect();
    assert_eq!(games, [23, 20, 3]);
    assert_eq!(
        rounded(send(&app, get("/api/stats/decks?sort=games&limit=1", "")).await.body),
        rounded(json!([row(&d.b, 23, 8, Some(8.0 / 23.0))]))
    );

    let all = send(&app, get("/api/stats/decks?version=all", "")).await.body;
    assert_eq!(
        rounded(all),
        rounded(json!([
            row(&d.c, 5, 4, Some(0.8)),
            row(&d.a, 22, 12, Some(12.0 / 22.0)),
            row(&d.b, 23, 8, Some(8.0 / 23.0))
        ]))
    );
    let old = send(&app, get("/api/stats/decks?version=1.27.0", "")).await.body;
    assert_eq!(rounded(old), rounded(json!([row(&d.c, 2, 2, Some(1.0)), row(&d.a, 2, 0, Some(0.0))])));
    assert_eq!(send(&app, get("/api/stats/decks?version=9.9.9", "")).await.body, json!([]));
    assert_eq!(send(&app, get("/api/stats/decks?version=latest", "")).await.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn card_stats(pool: PgPool) {
    fixture(&pool).await;
    let app = app(pool.clone());
    let res = send(&app, get("/api/stats/cards", "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    let t = 46.0;
    let b = |n| card(k(n), 23, 8, Some(8.0 / 23.0), t, Some("C"));
    let a = |n| card(k(n), 20, 12, Some(0.6), t, Some("A"));
    let expected = json!([
        card(k(5), 26, 10, Some(10.0 / 26.0), t, Some("C")),
        card(k(1), 23, 14, Some(14.0 / 23.0), t, Some("A")),
        b(6),
        b(7),
        b(8),
        a(2),
        a(3),
        a(4),
        card(k(9), 3, 2, Some(2.0 / 3.0), t, Some("B")),
        card(k(10), 3, 2, Some(2.0 / 3.0), t, Some("B")),
    ]);
    assert_eq!(res.body, expected);
    assert_eq!(send(&app, get("/api/stats/cards?version=1.29", "")).await.body, expected);

    let all = send(&app, get("/api/stats/cards?version=all", "")).await.body;
    let find = |id: Uuid| all.as_array().unwrap().iter().find(|c| c["card"] == json!(id)).unwrap().clone();
    assert_eq!(find(k(1)), card(k(1), 27, 16, Some(16.0 / 27.0), 50.0, Some("A")));
    assert_eq!(find(k(9)), card(k(9), 5, 4, Some(0.8), 50.0, Some("A")));
    assert_eq!(all.as_array().unwrap().len(), 10);
    let old = send(&app, get("/api/stats/cards?version=1.27.0", "")).await.body;
    assert_eq!(old[0], card(k(1), 4, 2, Some(0.5), 4.0, Some("B")));
    assert_eq!(old.as_array().unwrap().len(), 7);
}

fn ranked(rows: &[(i64, i64)]) -> Vec<CardStats> {
    let mut cards: Vec<CardStats> = rows
        .iter()
        .map(|&(games, wins)| CardStats {
            card: Uuid::nil(),
            games,
            wins,
            win_rate: None,
            play_rate: 0.0,
            win_rate_change: None,
            play_rate_change: None,
            adjusted_win_rate: None,
            tier: None,
        })
        .collect();
    rank(&mut cards);
    cards
}

fn tiers(rows: &[(i64, i64)]) -> Vec<Option<Tier>> {
    ranked(rows).iter().map(|c| c.tier).collect()
}

#[test]
fn tier_cuts_at_the_limits() {
    use Tier::*;
    let rows = [(34, 20), (34, 18), (34, 17), (34, 16), (34, 14)];
    assert_eq!(tiers(&rows), [Some(S), Some(A), Some(B), Some(C), Some(D)]);
}

#[test]
fn tier_with_few_cards_and_games() {
    use Tier::*;
    assert_eq!(tiers(&[(1, 1)]), [Some(B)]);
    assert_eq!(tiers(&[(1, 1), (1, 0)]), [Some(A), Some(C)]);
    let rows = [(1, 1), (34, 20), (34, 18), (34, 17), (34, 16), (34, 14)];
    assert_eq!(tiers(&rows), [Some(B), Some(S), Some(B), Some(B), Some(C), Some(D)]);
    assert_eq!(ranked(&rows)[0].adjusted_win_rate, Some(16.0 / 31.0));
}

#[test]
fn tier_without_spread() {
    assert_eq!(tiers(&[(20, 3); 6]), [Some(Tier::B); 6]);
}

#[test]
fn adjusted_win_rate_without_games() {
    let cards = ranked(&[(0, 0), (10, 5)]);
    assert_eq!(cards.iter().map(|c| c.adjusted_win_rate).collect::<Vec<_>>(), [None, Some(0.5)]);
    assert_eq!(cards.iter().map(|c| c.tier).collect::<Vec<_>>(), [None, Some(Tier::B)]);
}

#[sqlx::test]
async fn deck_detail_stats_and_winrate_sort(pool: PgPool) {
    let d = fixture(&pool).await;
    let app = app(pool.clone());
    let (_, a) = user(&pool, "76561190000000001").await;
    let (_, b) = user(&pool, "76561190000000002").await;
    let shuffled = [d.a[2], d.a[0], d.a[3], d.a[1]];
    let other = [k(11), k(12), k(13), k(14)];
    let mut ids = Vec::new();
    for cards in [&shuffled[..], &d.b, &d.c, &other, &d.c] {
        let body = json!({ "name": "S", "cards": cards, "talents": [0, 0, 0, 0] });
        ids.push(send(&app, req("POST", "/api/decks", &a, Some(body))).await.body["id"].as_i64().unwrap());
    }
    let detail = send(&app, get(&format!("/api/decks/{}", ids[0]), &a)).await.body;
    assert_eq!(
        rounded(detail["stats"].clone()),
        rounded(json!({
            "version": "1.29",
            "current": key_stats(20, 12, Some(0.6)),
            "all": key_stats(22, 12, Some(12.0 / 22.0))
        }))
    );
    let none = send(&app, get(&format!("/api/decks/{}", ids[3]), &a)).await.body;
    assert_eq!(none["stats"]["all"], key_stats(0, 0, None));

    sqlx::query("UPDATE decks SET status = 'public', published_at = now()").execute(&pool).await.unwrap();
    send(&app, req("PUT", &format!("/api/decks/{}/vote", ids[2]), &b, Some(json!({ "value": 1 })))).await;
    let sorted = send(&app, get("/api/decks?sort=winrate", "")).await.body;
    let order: Vec<_> = sorted.as_array().unwrap().iter().map(|d| d["id"].as_i64().unwrap()).collect();
    assert_eq!(order, [ids[0], ids[2], ids[4], ids[1], ids[3]]);
    let list_stats: Vec<Value> = sorted
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            rounded(
                json!({ "games": d["games"], "wins": d["wins"], "winRate": d["winRate"], "winScore": d["winScore"] }),
            )
        })
        .collect();
    let stats = |games: i64, wins: i64, win_rate: Option<f64>| {
        rounded(json!({ "games": games, "wins": wins, "winRate": win_rate, "winScore": wilson(games, wins) }))
    };
    assert_eq!(
        list_stats,
        [
            stats(20, 12, Some(0.6)),
            stats(3, 2, Some(2.0 / 3.0)),
            stats(3, 2, Some(2.0 / 3.0)),
            stats(23, 8, Some(8.0 / 23.0)),
            stats(0, 0, None)
        ]
    );
    let page = |offset: i64| get(&format!("/api/decks?sort=winrate&limit=2&offset={offset}"), "");
    let pages = [send(&app, page(0)).await.body, send(&app, page(2)).await.body, send(&app, page(4)).await.body];
    let paged: Vec<Vec<i64>> =
        pages.iter().map(|p| p.as_array().unwrap().iter().map(|d| d["id"].as_i64().unwrap()).collect()).collect();
    assert_eq!(paged, [vec![ids[0], ids[2]], vec![ids[4], ids[1]], vec![ids[3]]]);
}

#[sqlx::test]
async fn win_score_function(pool: PgPool) {
    let score = async |games: i64, wins: i64| -> Option<f64> {
        sqlx::query_scalar("SELECT win_score($1, $2)").bind(games).bind(wins).fetch_one(&pool).await.unwrap()
    };
    let three = |v: Option<f64>| v.map(|v| (v * 1000.0).round() / 1000.0);
    assert_eq!(score(0, 0).await, None);
    assert_eq!(score(2, 0).await, Some(0.0));
    assert_eq!(three(score(1, 1).await), Some(0.207));
    assert_eq!(three(score(5, 5).await), Some(0.566));
    assert_eq!(three(score(20, 12).await), Some(0.387));
    assert_eq!(three(score(151, 92).await), Some(0.530));
    for (games, wins) in [(1, 1), (5, 5), (20, 12), (151, 92)] {
        assert!((score(games, wins).await.unwrap() - wilson(games, wins).unwrap()).abs() < 1e-12);
    }
}

fn ids(cards: [&str; 4]) -> Vec<Uuid> {
    cards.iter().map(|c| c.parse().unwrap()).collect()
}

fn changes(body: &Value, id: Uuid) -> [Option<f64>; 2] {
    let row = body.as_array().unwrap().iter().find(|c| c["card"] == json!(id)).unwrap();
    ["winRateChange", "playRateChange"].map(|k| row[k].as_f64().map(|v| (v * 1e9).round()))
}

fn pts(win: f64, play: f64) -> [Option<f64>; 2] {
    [win, play].map(|v| Some((v * 1e9).round()))
}

fn at(days: i32, seat0: &[Uuid], seat1: &[Uuid], winner: i16) -> M {
    M { days, ..m(seat0, seat1, Some(winner)) }
}

fn without_changes(body: &Value) -> Vec<Value> {
    let strip = |c: &Value| json!([c["card"], c["games"], c["wins"], c["winRate"], c["playRate"]]);
    body.as_array().unwrap().iter().map(strip).collect()
}

#[sqlx::test]
async fn card_stats_week_trend(pool: PgPool) {
    let (a, b) = (ids(SEAT0_CARDS), ids(SEAT1_CARDS));
    let c = vec![a[0], a[1], b[0], b[1]];
    let n = &mut 0;
    add(&pool, n, at(1, &a, &b, 0), 12).await;
    add(&pool, n, at(1, &a, &b, 1), 8).await;
    add(&pool, n, at(1, &c, &b, 0), 5).await;
    add(&pool, n, at(8, &a, &b, 0), 7).await;
    add(&pool, n, at(8, &a, &b, 1), 12).await;
    add(&pool, n, at(13, &a, &c, 0), 1).await;
    add(&pool, n, at(15, &a, &b, 0), 5).await;
    add(&pool, n, M { version: "1.27.0", ..at(1, &a, &c, 0) }, 20).await;
    let app = app(pool.clone());

    let res = send(&app, get("/api/stats/cards", "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    assert_eq!(changes(&res.body, a[2]), pts(12.0 / 20.0 - 8.0 / 20.0, 20.0 / 50.0 - 20.0 / 40.0));
    assert_eq!(changes(&res.body, a[0]), pts(17.0 / 25.0 - 8.0 / 21.0, 25.0 / 50.0 - 21.0 / 40.0));
    assert_eq!(changes(&res.body, b[2]), pts(8.0 / 25.0 - 12.0 / 19.0, 25.0 / 50.0 - 19.0 / 40.0));
    assert_eq!(send(&app, get("/api/stats/cards?trend=week&version=1.29", "")).await.body, res.body);

    let all = send(&app, get("/api/stats/cards?version=all", "")).await.body;
    assert_eq!(changes(&all, a[2]), pts(32.0 / 40.0 - 8.0 / 20.0, 40.0 / 90.0 - 20.0 / 40.0));
    let old = send(&app, get("/api/stats/cards?version=1.27.0", "")).await.body;
    assert_eq!(changes(&old, a[2]), [None, None]);
    assert_eq!(send(&app, get("/api/stats/cards?trend=other", "")).await.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn card_stats_week_trend_one_game(pool: PgPool) {
    let deck = |s: u32| (s..s + 4).map(k).collect::<Vec<_>>();
    let (a, b, c, d) = (deck(1), deck(5), deck(9), deck(13));
    let n = &mut 0;
    add(&pool, n, at(1, &a, &b, 0), 1).await;
    add(&pool, n, at(8, &a, &b, 1), 1).await;
    add(&pool, n, at(1, &c, &d, 0), 1).await;
    let app = app(pool.clone());

    let res = send(&app, get("/api/stats/cards", "")).await.body;
    assert_eq!(changes(&res, a[0]), pts(1.0 / 1.0 - 0.0 / 1.0, 1.0 / 4.0 - 1.0 / 2.0));
    assert_eq!(changes(&res, b[0]), pts(0.0 / 1.0 - 1.0 / 1.0, 1.0 / 4.0 - 1.0 / 2.0));
    assert_eq!(changes(&res, c[0]), [None, None]);
    assert_eq!(changes(&res, d[0]), [None, None]);
}

fn test_catalog(versions: &[&str]) -> Catalog {
    let dir = std::env::temp_dir().join(format!("spam-stats-catalog-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for v in versions {
        let file =
            json!({ "appVersion": v, "languages": ["en"], "cards": [], "abilities": [], "talents": [], "tox": [] });
        std::fs::write(dir.join(format!("{v}.json")), file.to_string()).unwrap();
    }
    let catalog = Catalog::load(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    catalog
}

#[sqlx::test]
async fn card_stats_version_trend(pool: PgPool) {
    let (a, b) = (ids(SEAT0_CARDS), ids(SEAT1_CARDS));
    let c = vec![a[0], a[1], b[0], b[1]];
    let n = &mut 0;
    let on = |version, seat0: &[Uuid], seat1: &[Uuid], winner| M { version, ..m(seat0, seat1, Some(winner)) };
    add(&pool, n, on("1.28.1", &a, &b, 0), 12).await;
    add(&pool, n, on("1.28.1", &a, &b, 1), 8).await;
    add(&pool, n, on("1.27.0", &a, &b, 0), 5).await;
    add(&pool, n, on("1.27.0", &a, &b, 1), 15).await;
    add(&pool, n, on("1.27.0", &c, &b, 0), 10).await;
    add(&pool, n, on("1.9.0", &a, &b, 0), 20).await;
    add(&pool, n, on("2.0.0", &a, &b, 0), 20).await;
    let catalog = test_catalog(&["1.9.0", "1.27.0", "1.28.1"]);
    let app = api::router(state_with(pool.clone(), "https://steamcommunity.com/openid/login", catalog));
    let cards = |q: &str| get(&format!("/api/stats/cards?{q}"), "");

    let res = send(&app, cards("trend=version")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(changes(&res.body, a[2]), pts(12.0 / 20.0 - 5.0 / 20.0, 20.0 / 40.0 - 20.0 / 60.0));
    assert_eq!(changes(&res.body, b[2]), pts(8.0 / 20.0 - 15.0 / 30.0, 20.0 / 40.0 - 30.0 / 60.0));
    let week = send(&app, cards("")).await.body;
    assert_eq!(without_changes(&res.body), without_changes(&week));
    assert_eq!(week.as_array().unwrap().len(), 8);

    let older = send(&app, cards("trend=version&version=1.27.0")).await.body;
    assert_eq!(changes(&older, a[2]), pts(5.0 / 20.0 - 20.0 / 20.0, 20.0 / 60.0 - 20.0 / 40.0));
    for q in ["version=1.9.0", "version=all", "version=2.0.0"] {
        let body = send(&app, cards(&format!("trend=version&{q}"))).await.body;
        assert_eq!(changes(&body, a[2]), [None, None], "{q}");
    }
}

fn approx(v: Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(approx).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, approx(v))).collect()),
        Value::Number(n) if n.is_f64() => json!((n.as_f64().unwrap() * 1e9).round() / 1e9),
        v => v,
    }
}

fn pace(id: u32, short: (i64, i64), long: (i64, i64), curve: &[(i32, i64, i64)]) -> Value {
    let (p1, p2) = (short.1 as f64 / short.0 as f64, long.1 as f64 / long.0 as f64);
    let curve: Vec<Value> = curve.iter().map(|&(s, g, w)| json!({ "start": s, "games": g, "wins": w })).collect();
    json!({
        "card": k(id), "shortGames": short.0, "shortWins": short.1, "shortWinRate": p1,
        "longGames": long.0, "longWins": long.1, "longWinRate": p2, "gap": p1 - p2, "curve": curve
    })
}

#[sqlx::test]
async fn pace_stats(pool: PgPool) {
    let app = app(pool.clone());
    let empty = json!({ "turns": [], "median": null, "short": [], "long": [] });
    assert_eq!(send(&app, get("/api/stats/pace", "")).await.body, empty);
    let deck = |s: u32| (s..s + 4).map(k).collect::<Vec<_>>();
    let (w, l, noise, few, w2, v) = (deck(1), deck(5), deck(9), deck(13), deck(17), deck(25));
    let (short_foe, long_foe, f1, f2) = (deck(101), deck(105), deck(201), deck(205));
    let n = &mut 0;
    let at = |turns, seat0: &[Uuid], seat1: &[Uuid], winner| M { turns, ..m(seat0, seat1, Some(winner)) };
    let games = async |n: &mut u64, m: M, wins: usize, losses: usize| {
        add(&pool, n, M { winner: Some(0), ..m.clone() }, wins).await;
        add(&pool, n, M { winner: Some(1), ..m }, losses).await;
    };
    games(n, at(7, &w, &short_foe, 0), 8, 2).await;
    games(n, at(8, &w, &short_foe, 0), 8, 2).await;
    games(n, at(14, &w, &long_foe, 0), 6, 14).await;
    games(n, at(8, &l, &short_foe, 0), 4, 16).await;
    games(n, at(14, &l, &long_foe, 0), 16, 4).await;
    games(n, at(8, &noise, &short_foe, 0), 50, 50).await;
    games(n, at(14, &noise, &long_foe, 0), 50, 50).await;
    games(n, at(8, &few, &short_foe, 0), 1, 0).await;
    games(n, at(14, &few, &long_foe, 0), 1, 1).await;
    games(n, at(8, &w2, &short_foe, 0), 18, 2).await;
    games(n, at(14, &w2, &long_foe, 0), 6, 14).await;
    games(n, at(8, &f1, &f2, 0), 2, 0).await;
    let old = |m: M| M { version: "1.27.0", ..m };
    games(n, old(at(20, &v, &short_foe, 0)), 20, 0).await;
    games(n, old(at(30, &v, &long_foe, 0)), 0, 20).await;

    let res = send(&app, get("/api/stats/pace", "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    let body = res.body;
    assert_eq!(
        body["turns"],
        json!([{ "turns": 7, "matches": 10 }, { "turns": 8, "matches": 153 }, { "turns": 14, "matches": 162 }])
    );
    assert_eq!(body["median"], 8);
    let w_card = |id| pace(id, (20, 16), (20, 6), &[(7, 20, 16), (13, 20, 6)]);
    let l_card = |id| pace(id, (20, 4), (20, 16), &[(7, 20, 4), (13, 20, 16)]);
    let w2_card = |id| pace(id, (20, 18), (20, 6), &[(7, 20, 18), (13, 20, 6)]);
    let few_card = |id| pace(id, (1, 1), (2, 1), &[(7, 1, 1), (13, 2, 1)]);
    let short = json!([
        w2_card(17),
        w2_card(18),
        w2_card(19),
        w2_card(20),
        w_card(1),
        w_card(2),
        w_card(3),
        w_card(4),
        few_card(13),
        few_card(14)
    ]);
    let long = json!([l_card(5), l_card(6), l_card(7), l_card(8)]);
    assert_eq!(approx(body["short"].clone()), approx(short));
    assert_eq!(approx(body["long"].clone()), approx(long.clone()));
    assert_eq!(approx(body["short"][4]["gap"].clone()), approx(body["short"][8]["gap"].clone()));
    assert_eq!(send(&app, get("/api/stats/pace?version=1.29", "")).await.body, body);

    let old = send(&app, get("/api/stats/pace?version=1.27.0", "")).await.body;
    assert_eq!(old["median"], 20);
    let v_card = |id| pace(id, (20, 20), (20, 0), &[(19, 20, 20), (28, 20, 0)]);
    assert_eq!(approx(old["short"].clone()), approx(json!([v_card(25), v_card(26), v_card(27), v_card(28)])));
    assert_eq!(old["long"], json!([]));

    let all = send(&app, get("/api/stats/pace?version=all", "")).await.body;
    assert_eq!(all["median"], Value::Null);
    assert_eq!(all["turns"].as_array().unwrap().len(), 5);
    assert_eq!(
        approx(all["short"].clone()),
        approx(json!([
            v_card(25),
            v_card(26),
            v_card(27),
            v_card(28),
            w2_card(17),
            w2_card(18),
            w2_card(19),
            w2_card(20),
            w_card(1),
            w_card(2)
        ]))
    );
    assert_eq!(approx(all["long"].clone()), approx(long));
    assert_eq!(send(&app, get("/api/stats/pace?version=latest", "")).await.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn history_stats(pool: PgPool) {
    let app = app(pool.clone());
    assert_eq!(send(&app, get("/api/stats/history", "")).await.body, json!({ "weeks": [], "versions": [] }));
    let x = ids([
        "059b42d0-2de6-46b1-baab-fc61f0bb2ac3",
        "0c8c383b-2207-4d18-b378-4f2a3795a58e",
        "1c57782f-6347-4b61-b052-a263ce519f5c",
        "0b940993-1523-46b8-ac0b-cde93989e01f",
    ]);
    let y = vec![
        "0d26bb73-4cd0-44fb-aba6-5b14d93d6249".parse().unwrap(),
        "165dce19-5697-4e44-a200-c1478fe44a03".parse().unwrap(),
        "2bb3b47f-7ac9-4a86-9ec9-7db626b6b56f".parse().unwrap(),
        k(1),
    ];
    let n = &mut 0;
    let on = |end: &str, version, winner| M { end: Some(end.into()), version, ..m(&x, &y, winner) };
    add(&pool, n, on("2026-03-04T12:00:00Z", "1.27.0", Some(0)), 1).await;
    add(&pool, n, on("2026-03-08T23:30:00Z", "1.28.1", Some(1)), 1).await;
    add(&pool, n, on("2026-03-09T00:30:00Z", "1.28.1", None), 1).await;
    add(&pool, n, M { ai: true, ..on("2026-03-09T00:30:00Z", "1.28.1", Some(0)) }, 1).await;

    let res = send(&app, get("/api/stats/history", "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    let week = |week, element, games: i64, wins: i64| json!({ "week": week, "element": element, "games": games, "wins": wins, "winRate": wins as f64 / games as f64 });
    assert_eq!(
        res.body,
        json!({
            "weeks": [
                week("2026-03-02", "earth", 2, 1),
                week("2026-03-02", "fire", 4, 2),
                week("2026-03-02", "shadow", 6, 3),
                week("2026-03-02", "water", 2, 1),
                week("2026-03-09", "earth", 1, 0),
                week("2026-03-09", "fire", 2, 0),
                week("2026-03-09", "shadow", 3, 0),
                week("2026-03-09", "water", 1, 0),
            ],
            "versions": [
                { "version": "1.27.0", "start": "2026-03-04T12:00:00Z" },
                { "version": "1.28.1", "start": "2026-03-08T23:30:00Z" },
            ]
        })
    );
}

#[sqlx::test]
async fn overview_stats(pool: PgPool) {
    let app = app(pool.clone());
    let empty = send(&app, get("/api/stats/overview", "")).await.body;
    assert_eq!((&empty["matches"], &empty["players"], &empty["decks"]), (&json!(0), &json!(0), &json!(0)));
    let today = chrono::Utc::now().date_naive();
    let days = |body: &Value| -> Vec<(String, i64)> {
        body["days"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d["day"].as_str().unwrap().to_string(), d["matches"].as_i64().unwrap()))
            .collect()
    };
    let empty_days = days(&empty);
    assert_eq!(empty_days.len(), 30);
    assert_eq!(empty_days[0].0, (today - chrono::Days::new(29)).to_string());
    assert_eq!(empty_days[29].0, today.to_string());
    assert!(empty_days.iter().all(|d| d.1 == 0));

    let deck = |s: u32| (s..s + 4).map(k).collect::<Vec<_>>();
    let (a, b, c) = (deck(1), deck(5), deck(9));
    let n = &mut 0;
    let late = format!("{}T23:30:00Z", today - chrono::Days::new(2));
    let early = format!("{}T00:30:00Z", today - chrono::Days::new(1));
    add(&pool, n, M { end: Some(late), ..m(&a, &b, Some(0)) }, 1).await;
    add(&pool, n, M { end: Some(early), ..m(&a, &c, Some(1)) }, 2).await;
    add(&pool, n, M { ai: true, ..m(&a, &b, Some(0)) }, 1).await;
    add(&pool, n, M { version: "1.27.0", days: 40, ..m(&b, &c, Some(0)) }, 1).await;
    let (_, _) = user(&pool, "76561190000000001").await;
    let (_, _) = user(&pool, "76561190000000002").await;
    let (_, _) = user(&pool, "76561190000000003").await;
    sqlx::query(
        "INSERT INTO uploads (game_uid, user_id, seat)
         SELECT 'match-1', id, 0 FROM users WHERE steam_id = '76561190000000001'
         UNION ALL SELECT 'match-1', id, 1 FROM users WHERE steam_id = '76561190000000002'
         UNION ALL SELECT 'match-2', id, 0 FROM users WHERE steam_id = '76561190000000001'
         UNION ALL SELECT 'match-4', id, 0 FROM users WHERE steam_id = '76561190000000003'
         UNION ALL SELECT 'match-5', id, 0 FROM users WHERE steam_id = '76561190000000003'",
    )
    .execute(&pool)
    .await
    .unwrap();

    let res = send(&app, get("/api/stats/overview", "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    assert_eq!((&res.body["matches"], &res.body["players"], &res.body["decks"]), (&json!(3), &json!(2), &json!(3)));
    let got = days(&res.body);
    assert_eq!(got.len(), 30);
    assert_eq!(got[27], ((today - chrono::Days::new(2)).to_string(), 1));
    assert_eq!(got[28], ((today - chrono::Days::new(1)).to_string(), 2));
    assert_eq!(got.iter().map(|d| d.1).sum::<i64>(), 3);

    let old = send(&app, get("/api/stats/overview?version=1.27.0", "")).await.body;
    assert_eq!((&old["matches"], &old["players"], &old["decks"]), (&json!(1), &json!(1), &json!(2)));
    assert!(days(&old).iter().all(|d| d.1 == 0));
    let all = send(&app, get("/api/stats/overview?version=all", "")).await.body;
    assert_eq!((&all["matches"], &all["players"], &all["decks"]), (&json!(4), &json!(3), &json!(3)));
    assert_eq!(send(&app, get("/api/stats/overview?version=latest", "")).await.status, StatusCode::BAD_REQUEST);
}

fn duo(a: u32, b: u32, games: i64, wins: i64) -> Value {
    json!({
        "cards": [k(a), k(b)], "games": games, "wins": wins,
        "winRate": wins as f64 / games as f64, "winScore": wilson(games, wins)
    })
}

#[sqlx::test]
async fn duo_stats(pool: PgPool) {
    let app = app(pool.clone());
    assert_eq!(send(&app, get("/api/stats/duos", "")).await.body, json!([]));
    let deck = |s: u32| (s..s + 4).map(k).collect::<Vec<_>>();
    let (a, b, c) = (deck(1), deck(5), deck(9));
    let d = vec![k(1), k(2), k(13), k(14)];
    let b2 = vec![k(5), k(6), k(15), k(16)];
    let c2 = vec![k(9), k(10), k(17), k(18)];
    let e = deck(19);
    let n = &mut 0;
    add(&pool, n, m(&a, &b, Some(0)), 6).await;
    add(&pool, n, m(&a, &b, Some(1)), 4).await;
    add(&pool, n, m(&a, &c, Some(0)), 6).await;
    add(&pool, n, m(&a, &c, Some(1)), 4).await;
    add(&pool, n, m(&d, &b2, Some(0)), 10).await;
    add(&pool, n, m(&c2, &e, Some(0)), 5).await;
    add(&pool, n, m(&c2, &e, Some(1)), 4).await;
    add(&pool, n, M { version: "1.27.0", ..m(&b, &c, Some(0)) }, 10).await;
    add(&pool, n, M { version: "1.27.0", ..m(&b2, &c2, Some(0)) }, 10).await;

    let res = send(&app, get("/api/stats/duos", "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    let body = res.body;
    assert_eq!(body.as_array().unwrap().len(), 24);
    let one_deck = [(1, 13), (1, 14), (2, 13), (2, 14), (13, 14)].map(|(a, b)| duo(a, b, 10, 10));
    let top = json!([&one_deck[..], &[duo(1, 2, 30, 22)]].concat());
    assert_eq!(rounded(json!(body.as_array().unwrap()[..6])), rounded(top));
    assert_eq!(rounded(body[23].clone()), rounded(duo(5, 7, 10, 4)));
    assert_eq!(send(&app, get("/api/stats/duos?version=1.29", "")).await.body, body);

    let old = send(&app, get("/api/stats/duos?version=1.27.0", "")).await.body;
    assert_eq!(old.as_array().unwrap().len(), 22);
    assert_eq!(rounded(old[0].clone()), rounded(duo(5, 6, 20, 20)));
    assert_eq!(rounded(old[11].clone()), rounded(duo(9, 10, 20, 0)));
    let all = send(&app, get("/api/stats/duos?version=all", "")).await.body;
    assert_eq!(all.as_array().unwrap().len(), 24);
    assert_eq!(rounded(all[5].clone()), rounded(duo(1, 2, 30, 22)));
    assert_eq!(rounded(all[11].clone()), rounded(duo(5, 6, 40, 24)));
    assert_eq!(send(&app, get("/api/stats/duos?version=latest", "")).await.status, StatusCode::BAD_REQUEST);
}

fn counter(id: u32, games: i64, wins: i64) -> Value {
    json!({
        "card": k(id), "games": games, "wins": wins,
        "winRate": wins as f64 / games as f64, "winScore": wilson(games, wins)
    })
}

#[sqlx::test]
async fn counter_stats(pool: PgPool) {
    let app = app(pool.clone());
    let q = |query: &str| get(&format!("/api/stats/counters?{query}"), "");
    let one = format!("against={}", k(1));
    let two = format!("against={},{}", k(1), k(2));
    assert_eq!(send(&app, q(&one)).await.body, json!({ "games": 0, "cards": [] }));
    let deck = |s: u32| (s..s + 4).map(k).collect::<Vec<_>>();
    let (a, b, d) = (deck(1), deck(5), deck(14));
    let c = vec![k(1), k(9), k(10), k(11)];
    let n = &mut 0;
    add(&pool, n, m(&a, &b, Some(1)), 6).await;
    add(&pool, n, m(&a, &b, Some(0)), 4).await;
    add(&pool, n, m(&c, &b, Some(1)), 5).await;
    add(&pool, n, m(&a, &c, Some(1)), 7).await;
    add(&pool, n, m(&a, &c, Some(0)), 3).await;
    add(&pool, n, m(&d, &a, Some(0)), 9).await;
    add(&pool, n, M { version: "1.27.0", ..m(&a, &b, Some(0)) }, 10).await;

    let res = send(&app, q(&one)).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    let b_cards = |g, w| (5..9).map(|i| counter(i, g, w)).collect::<Vec<_>>();
    let c_cards = |g, w| (9..12).map(|i| counter(i, g, w)).collect::<Vec<_>>();
    let a_cards = |g, w| (2..5).map(|i| counter(i, g, w)).collect::<Vec<_>>();
    let d_cards = (14..18).map(|i| counter(i, 9, 9)).collect::<Vec<_>>();
    let cards = [d_cards.clone(), b_cards(15, 11), c_cards(10, 7), a_cards(10, 3)].concat();
    assert_eq!(rounded(res.body), rounded(json!({ "games": 44, "cards": cards })));

    let both = send(&app, q(&two)).await.body;
    let cards = [d_cards, c_cards(10, 7), b_cards(10, 6)].concat();
    assert_eq!(rounded(both), rounded(json!({ "games": 29, "cards": cards })));
    let reversed = send(&app, q(&format!("against={},{}&version=1.29", k(2), k(1)))).await.body;
    assert_eq!(reversed["games"], 29);

    let old = send(&app, q(&format!("{one}&version=1.27.0"))).await.body;
    assert_eq!(rounded(old), rounded(json!({ "games": 10, "cards": b_cards(10, 0) })));
    let all = send(&app, q(&format!("{one}&version=all"))).await.body;
    assert_eq!(all["games"], 54);
    assert!(rounded(all["cards"].clone()).as_array().unwrap().contains(&rounded(counter(5, 25, 11))));

    let five = (1..6).map(|i| k(i).to_string()).collect::<Vec<_>>().join(",");
    for bad in [
        String::new(),
        "against=".into(),
        format!("against={five}"),
        "against=nope".into(),
        format!("against={},{}", k(1), k(1)),
        format!("{one}&version=latest"),
    ] {
        assert_eq!(send(&app, q(&bad)).await.status, StatusCode::BAD_REQUEST, "{bad}");
    }
}

#[sqlx::test]
async fn one_game_is_listed(pool: PgPool) {
    let app = app(pool.clone());
    let (a, b) = (vec![k(1), k(2), k(3), k(4)], vec![k(5), k(6), k(7), k(8)]);
    add(&pool, &mut 0, m(&a, &b, Some(0)), 1).await;

    let duos = send(&app, get("/api/stats/duos", "")).await.body;
    assert_eq!(duos.as_array().unwrap().len(), 12);
    assert_eq!(rounded(duos[0].clone()), rounded(duo(1, 2, 1, 1)));
    assert_eq!(rounded(duos[11].clone()), rounded(duo(7, 8, 1, 0)));

    let counters = send(&app, get(&format!("/api/stats/counters?against={}", k(1)), "")).await.body;
    let cards: Vec<Value> = (5..9).map(|i| counter(i, 1, 0)).collect();
    assert_eq!(rounded(counters), rounded(json!({ "games": 1, "cards": cards })));

    let stats = send(&app, get("/api/stats/cards", "")).await.body;
    let tiers: Vec<&Value> = stats.as_array().unwrap().iter().map(|c| &c["tier"]).collect();
    assert_eq!(tiers, [&json!("A"); 4].into_iter().chain([&json!("C"); 4]).collect::<Vec<_>>());
}

#[sqlx::test]
async fn list_limits(pool: PgPool) {
    let app = app(pool.clone());
    let pool8: Vec<u32> = (1..=8).collect();
    let mut decks = Vec::new();
    for a in 0..8 {
        for b in a + 1..8 {
            for c in b + 1..8 {
                for d in c + 1..8 {
                    decks.push([pool8[a], pool8[b], pool8[c], pool8[d]].map(k).to_vec());
                }
            }
        }
    }
    assert_eq!(decks.len(), 70);
    let n = &mut 0;
    for i in 0..35 {
        add(&pool, n, m(&decks[i], &decks[69 - i], Some(0)), 2).await;
    }
    let duos = send(&app, get("/api/stats/duos", "")).await.body;
    let duos = duos.as_array().unwrap();
    assert_eq!(duos.len(), 24);
    assert!(duos.iter().all(|d| d["games"] == 30));

    let target: Vec<Uuid> = (201..205).map(k).collect();
    for f in 0..7 {
        let foe: Vec<Uuid> = (301 + f * 4..305 + f * 4).map(k).collect();
        add(&pool, n, m(&target, &foe, Some(1)), 10).await;
    }
    let counters = send(&app, get(&format!("/api/stats/counters?against={}", k(201)), "")).await.body;
    assert_eq!(counters["games"], 70);
    assert_eq!(counters["cards"].as_array().unwrap().len(), 24);
}

fn starred(seat0: &[Uuid], seat1: &[Uuid], winner: i16, stars: [Option<i32>; 2]) -> M {
    M { stars, ..m(seat0, seat1, Some(winner)) }
}

fn games_of(body: &Value, key: &str, value: Value) -> (i64, i64) {
    let row = body.as_array().unwrap().iter().find(|r| r[key] == value).unwrap();
    (row["games"].as_i64().unwrap(), row["wins"].as_i64().unwrap())
}

#[sqlx::test]
async fn min_stars_filter(pool: PgPool) {
    let (a, b) = (ids(SEAT0_CARDS), ids(SEAT1_CARDS));
    let n = &mut 0;
    add(&pool, n, starred(&a, &b, 0, [Some(40), Some(50)]), 3).await;
    add(&pool, n, starred(&a, &b, 1, [Some(10), None]), 2).await;
    add(&pool, n, starred(&a, &b, 0, [None, None]), 1).await;
    add(&pool, n, starred(&a, &b, 1, [Some(70), Some(20)]), 1).await;
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let body = json!({ "name": "D", "cards": SEAT0_CARDS, "talents": [0, 0, 0, 0] });
    let deck = send(&app, req("POST", "/api/decks", &cookie, Some(body))).await.body["id"].as_i64().unwrap();
    send(&app, req("POST", &format!("/api/decks/{deck}/publish"), &cookie, None)).await;
    let body = async |path: &str, stars: &str| {
        let sep = if path.contains('?') { '&' } else { '?' };
        let uri = if stars.is_empty() { path.to_string() } else { format!("{path}{sep}minStars={stars}") };
        let res = send(&app, get(&uri, "")).await;
        assert_eq!(res.status, StatusCode::OK, "{uri}");
        res.body
    };

    let stars: Vec<Option<i32>> =
        sqlx::query_scalar("SELECT DISTINCT stars FROM deck_results ORDER BY 1").fetch_all(&pool).await.unwrap();
    assert_eq!(stars, [Some(10), Some(20), Some(40), None]);

    let decks = body("/api/stats/decks", "").await;
    assert_eq!(decks, send(&app, get("/api/stats/decks?version=1.29", "")).await.body);
    for (stars, a_games, b_games) in
        [("", (7, 4), (7, 3)), ("0", (6, 3), (6, 3)), ("20", (4, 3), (4, 1)), ("21", (3, 3), (3, 0))]
    {
        let decks = body("/api/stats/decks", stars).await;
        assert_eq!(games_of(&decks, "cards", key(&a)), a_games, "{stars}");
        assert_eq!(games_of(&decks, "cards", key(&b)), b_games, "{stars}");
    }
    assert_eq!(body("/api/stats/decks", "41").await, json!([]));

    for (stars, matches, decks) in [("", 7, 2), ("0", 6, 2), ("21", 3, 2), ("41", 0, 0)] {
        let overview = body("/api/stats/overview", stars).await;
        assert_eq!((&overview["matches"], &overview["decks"]), (&json!(matches), &json!(decks)), "{stars}");
        let days: i64 = overview["days"].as_array().unwrap().iter().map(|d| d["matches"].as_i64().unwrap()).sum();
        assert_eq!(days, matches, "{stars}");
    }

    let cards = body("/api/stats/cards", "21").await;
    assert_eq!(games_of(&cards, "card", json!(a[0])), (3, 3));
    assert_eq!(games_of(&cards, "card", json!(b[0])), (3, 0));
    assert_eq!(cards[0]["playRate"], 0.5);
    assert_eq!(games_of(&body("/api/stats/cards", "").await, "card", json!(a[0])), (7, 4));

    let duos = body("/api/stats/duos", "").await;
    assert_eq!(games_of(&duos, "cards", json!(sorted_pair(a[0], a[1]))), (7, 4));
    let duos = body("/api/stats/duos", "0").await;
    assert_eq!(games_of(&duos, "cards", json!(sorted_pair(a[0], a[1]))), (6, 3));

    let against = format!("/api/stats/counters?against={}", a[0]);
    for (stars, games) in [("", 7), ("0", 6), ("21", 3), ("41", 0)] {
        assert_eq!(body(&against, stars).await["games"], games, "{stars}");
    }
    let counters = body(&against, "21").await;
    assert_eq!(games_of(&counters["cards"], "card", json!(b[0])), (3, 0));

    for (stars, matches) in [("", 7), ("0", 6), ("21", 3)] {
        assert_eq!(body("/api/stats/pace", stars).await["turns"], json!([{ "turns": 10, "matches": matches }]));
    }
    assert_eq!(body("/api/stats/pace", "41").await["turns"], json!([]));

    for path in [format!("/api/stats/cards/{}/matchups", a[0]), format!("/api/decks/{deck}/matchups")] {
        assert_eq!(games_of(&body(&path, "").await["strong"], "card", json!(b[0])), (7, 4));
        assert_eq!(games_of(&body(&path, "15").await["strong"], "card", json!(b[0])), (4, 3));
        assert_eq!(body(&path, "0").await, json!({ "strong": [], "weak": [] }));
    }

    for path in [
        "/api/stats/decks".to_string(),
        "/api/stats/cards".into(),
        "/api/stats/overview".into(),
        "/api/stats/duos".into(),
        against.clone(),
        "/api/stats/pace".into(),
        format!("/api/stats/cards/{}/matchups", a[0]),
        format!("/api/decks/{deck}/matchups"),
    ] {
        let sep = if path.contains('?') { '&' } else { '?' };
        let res = send(&app, get(&format!("{path}{sep}minStars=-1"), "")).await;
        assert_eq!(res.status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(res.body, json!({ "error": "minStars must be 0 or more" }), "{path}");
    }
}

fn sorted_pair(x: Uuid, y: Uuid) -> [Uuid; 2] {
    if x < y { [x, y] } else { [y, x] }
}

fn key(deck: &[Uuid]) -> Value {
    let mut deck = deck.to_vec();
    deck.sort();
    json!(deck)
}

#[sqlx::test]
async fn min_stars_card_trend(pool: PgPool) {
    let deck = |s: u32| (s..s + 4).map(k).collect::<Vec<_>>();
    let (a, b, c) = (deck(1), deck(5), deck(9));
    let n = &mut 0;
    let star = Some(40);
    add(&pool, n, starred(&a, &b, 0, [star, star]), 3).await;
    add(&pool, n, starred(&c, &b, 0, [None, None]), 2).await;
    add(&pool, n, M { days: 8, ..starred(&a, &b, 1, [star, star]) }, 1).await;
    add(&pool, n, M { days: 8, ..starred(&c, &b, 1, [star, star]) }, 1).await;
    let app = app(pool.clone());

    let all = send(&app, get("/api/stats/cards", "")).await.body;
    assert_eq!(changes(&all, a[0]), pts(1.0, 3.0 / 10.0 - 1.0 / 4.0));
    assert_eq!(changes(&all, c[0]), pts(1.0, 2.0 / 10.0 - 1.0 / 4.0));
    let play = |body: &Value, id: Uuid| {
        body.as_array().unwrap().iter().find(|r| r["card"] == json!(id)).unwrap()["playRate"].clone()
    };
    assert_eq!(play(&all, a[0]), json!(4.0 / 14.0));

    let filtered = send(&app, get("/api/stats/cards?minStars=0", "")).await.body;
    assert_eq!(changes(&filtered, a[0]), pts(1.0, 3.0 / 6.0 - 1.0 / 4.0));
    assert_eq!(changes(&filtered, c[0]), [None, None]);
    assert_eq!(changes(&filtered, b[0]), pts(-1.0, 0.0));
    assert_eq!(play(&filtered, a[0]), json!(4.0 / 10.0));
    assert_eq!(games_of(&filtered, "card", json!(c[0])), (1, 0));
}

#[sqlx::test]
async fn max_rank_filter(pool: PgPool) {
    let (a, b) = (ids(SEAT0_CARDS), ids(SEAT1_CARDS));
    let n = &mut 0;
    add(&pool, n, M { rank: [Some(80), Some(400)], ..m(&a, &b, Some(0)) }, 3).await;
    add(&pool, n, M { rank: [Some(900), None], ..m(&a, &b, Some(1)) }, 2).await;
    add(&pool, n, M { rank: [None, Some(1000)], ..m(&a, &b, Some(1)) }, 1).await;
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let body = json!({ "name": "D", "cards": SEAT0_CARDS, "talents": [0, 0, 0, 0] });
    let deck = send(&app, req("POST", "/api/decks", &cookie, Some(body))).await.body["id"].as_i64().unwrap();
    send(&app, req("POST", &format!("/api/decks/{deck}/publish"), &cookie, None)).await;
    let body = async |path: &str, top: &str| {
        let sep = if path.contains('?') { '&' } else { '?' };
        let uri = if top.is_empty() { path.to_string() } else { format!("{path}{sep}maxRank={top}") };
        let res = send(&app, get(&uri, "")).await;
        assert_eq!(res.status, StatusCode::OK, "{uri}");
        res.body
    };

    for (top, a_games, b_games) in [("", (6, 3), (6, 3)), ("1000", (5, 3), (4, 1)), ("500", (3, 3), (3, 0))] {
        let decks = body("/api/stats/decks", top).await;
        assert_eq!(games_of(&decks, "cards", key(&a)), a_games, "{top}");
        assert_eq!(games_of(&decks, "cards", key(&b)), b_games, "{top}");
        let cards = body("/api/stats/cards", top).await;
        assert_eq!(games_of(&cards, "card", json!(a[0])), a_games, "{top}");
    }
    let decks = body("/api/stats/decks", "100").await;
    assert_eq!(decks.as_array().unwrap().len(), 1);
    assert_eq!(games_of(&decks, "cards", key(&a)), (3, 3));

    let overview = body("/api/stats/overview", "500").await;
    assert_eq!((&overview["matches"], &overview["decks"]), (&json!(3), &json!(2)));
    assert_eq!(body("/api/stats/overview", "100").await["decks"], 1);
    let duos = body("/api/stats/duos", "1000").await;
    assert_eq!(games_of(&duos, "cards", json!(sorted_pair(b[0], b[1]))), (4, 1));
    let against = format!("/api/stats/counters?against={}", a[0]);
    let counters = body(&against, "500").await;
    assert_eq!(counters["games"], 3);
    assert_eq!(games_of(&counters["cards"], "card", json!(b[0])), (3, 0));
    assert_eq!(body("/api/stats/pace", "500").await["turns"], json!([{ "turns": 10, "matches": 3 }]));
    for path in [format!("/api/stats/cards/{}/matchups", a[0]), format!("/api/decks/{deck}/matchups")] {
        assert_eq!(games_of(&body(&path, "1000").await["strong"], "card", json!(b[0])), (5, 3));
    }
    assert_eq!(body(&format!("/api/stats/cards/{}/replay", a[0]), "500").await["games"], 0);
    assert_eq!(body("/api/stats/tox", "500").await, json!({ "games": 0, "tox": [] }));

    for path in [
        "/api/stats/decks".to_string(),
        "/api/stats/cards".into(),
        "/api/stats/overview".into(),
        "/api/stats/duos".into(),
        against.clone(),
        "/api/stats/pace".into(),
        "/api/stats/tox".into(),
        format!("/api/stats/cards/{}/matchups", a[0]),
        format!("/api/stats/cards/{}/replay", a[0]),
        format!("/api/decks/{deck}/matchups"),
    ] {
        let sep = if path.contains('?') { '&' } else { '?' };
        for top in ["50", "0", "200"] {
            let res = send(&app, get(&format!("{path}{sep}maxRank={top}"), "")).await;
            assert_eq!(res.status, StatusCode::BAD_REQUEST, "{path} {top}");
            assert_eq!(res.body, json!({ "error": "maxRank must be 100, 500 or 1000" }), "{path}");
        }
    }
}

async fn hp(pool: &PgPool, uid: &str, rows: &[(i16, i32, i32)]) {
    for &(seat, turn, hp) in rows {
        sqlx::query("INSERT INTO hp_turns (game_uid, seat, turn, hp, decoder_version) VALUES ($1, $2, $3, $4, 2)")
            .bind(uid)
            .bind(seat)
            .bind(turn)
            .bind(hp)
            .execute(pool)
            .await
            .unwrap();
    }
}

#[sqlx::test]
async fn deck_behind_in_hp(pool: PgPool) {
    let (a, b) = (ids(SEAT0_CARDS), ids(SEAT1_CARDS));
    let n = &mut 0;
    add(&pool, n, m(&a, &b, Some(0)), 2).await;
    add(&pool, n, m(&a, &b, Some(1)), 1).await;
    add(&pool, n, m(&a, &b, Some(0)), 1).await;
    add(&pool, n, m(&a, &b, Some(1)), 1).await;
    add(&pool, n, m(&b, &a, Some(1)), 1).await;
    add(&pool, n, M { version: "1.27.0", ..m(&a, &b, Some(1)) }, 1).await;
    hp(&pool, "match-1", &[(0, 1, 2040), (1, 1, 2560), (0, 2, 1530), (1, 2, 1600)]).await;
    hp(&pool, "match-2", &[(0, 1, 1275), (1, 1, 1920), (0, 2, 1275), (1, 2, 0)]).await;
    hp(&pool, "match-3", &[(0, 1, 2550), (1, 1, 2560), (0, 2, 0), (1, 2, 1600)]).await;
    hp(&pool, "match-4", &[(0, 1, 100), (0, 2, 50)]).await;
    hp(&pool, "match-6", &[(0, 1, 2400), (1, 1, 2040)]).await;
    hp(&pool, "match-7", &[(0, 1, 2040), (1, 1, 3200)]).await;
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let body = json!({ "name": "D", "cards": SEAT0_CARDS, "talents": [0, 0, 0, 0] });
    let deck = send(&app, req("POST", "/api/decks", &cookie, Some(body))).await.body["id"].as_i64().unwrap();
    let stats = send(&app, get(&format!("/api/decks/{deck}"), &cookie)).await.body["stats"].clone();
    let fields = |s: &Value| {
        let keys =
            ["hpGames", "behindGames", "behindWins", "behindWinRate", "behindWinScore", "leadWins", "leadWinShare"];
        rounded(Value::Object(keys.iter().map(|k| (k.to_string(), s[*k].clone())).collect()))
    };
    let expected = |hp_games: i64, behind: i64| {
        rounded(json!({
            "hpGames": hp_games, "behindGames": behind, "behindWins": 1, "behindWinRate": 1.0 / behind as f64,
            "behindWinScore": wilson(behind, 1), "leadWins": 2, "leadWinShare": 2.0 / 3.0
        }))
    };
    assert_eq!(fields(&stats["current"]), expected(4, 2));
    assert_eq!(fields(&stats["all"]), expected(5, 3));
    assert_eq!((&stats["current"]["games"], &stats["current"]["wins"]), (&json!(6), &json!(4)));

    let body = json!({ "name": "E", "cards": SEAT1_CARDS, "talents": [0, 0, 0, 0] });
    let other = send(&app, req("POST", "/api/decks", &cookie, Some(body))).await.body["id"].as_i64().unwrap();
    let current = &send(&app, get(&format!("/api/decks/{other}"), &cookie)).await.body["stats"]["current"];
    assert_eq!(
        fields(current),
        rounded(json!({
            "hpGames": 4, "behindGames": 4, "behindWins": 1, "behindWinRate": 0.25, "behindWinScore": wilson(4, 1),
            "leadWins": 0, "leadWinShare": 0.0
        }))
    );
}

async fn buys(pool: &PgPool, uid: &str, rows: &[(i32, i32, &str, &str)]) {
    for seat in [0i16, 1] {
        sqlx::query("INSERT INTO match_event_sources (game_uid, seat, own, decoder_version) VALUES ($1, $2, true, 2)")
            .bind(uid)
            .bind(seat)
            .execute(pool)
            .await
            .unwrap();
    }
    for &(idx, turn, card, tox) in rows {
        sqlx::query(
            "INSERT INTO shop_buys (game_uid, seat, idx, turn, card, tox, decoder_version)
             VALUES ($1, 0, $2, $3, $4::uuid, $5::uuid, 2)",
        )
        .bind(uid)
        .bind(idx)
        .bind(turn)
        .bind(card)
        .bind(tox)
        .execute(pool)
        .await
        .unwrap();
    }
}

#[sqlx::test]
async fn tox_win_rate_by_buy_turn(pool: PgPool) {
    let (a, b) = (ids(SEAT0_CARDS), ids(SEAT1_CARDS));
    let n = &mut 0;
    add(&pool, n, m(&a, &b, Some(0)), 1).await;
    add(&pool, n, m(&a, &b, Some(1)), 1).await;
    add(&pool, n, m(&a, &b, Some(0)), 2).await;
    let [c0, c1, ..] = SEAT0_CARDS;
    buys(&pool, "match-1", &[(0, 3, c0, TOX[0]), (1, 8, c0, TOX[0]), (2, 11, c0, TOX[1])]).await;
    buys(&pool, "match-2", &[(0, 7, c0, TOX[0])]).await;
    buys(&pool, "match-3", &[(0, 6, c0, TOX[0]), (1, 6, c1, TOX[1])]).await;
    buys(&pool, "match-4", &[]).await;
    let app = app(pool.clone());
    let uri = format!("/api/stats/cards/{c0}/replay?version=1.29");
    let res = send(&app, get(&uri, "")).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body["games"], 4);
    let turns = |tox: &str| {
        let row = res.body["tox"].as_array().unwrap().iter().find(|t| t["tox"] == tox).unwrap();
        rounded(row["turns"].clone())
    };
    let bucket = |from: i32, to: Option<i32>, games: i64, wins: i64| {
        json!({
            "from": from, "to": to, "games": games, "wins": wins,
            "winRate": (games > 0).then(|| wins as f64 / games as f64), "winScore": wilson(games, wins)
        })
    };
    assert_eq!(
        turns(TOX[0]),
        rounded(json!([bucket(1, Some(5), 1, 1), bucket(6, Some(10), 2, 1), bucket(11, None, 0, 0)]))
    );
    assert_eq!(
        turns(TOX[1]),
        rounded(json!([bucket(1, Some(5), 0, 0), bucket(6, Some(10), 0, 0), bucket(11, None, 1, 1)]))
    );
    let res = send(&app, get(&format!("{uri}&minStars=1"), "")).await;
    assert_eq!((&res.body["games"], &res.body["tox"]), (&json!(0), &json!([])));
}
