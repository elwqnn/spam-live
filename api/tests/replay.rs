mod common;

use std::{collections::HashMap, path::Path};

use api::replay::{DECODER_VERSION, decode};
use axum::http::StatusCode;
use common::*;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn decks() -> [Vec<Uuid>; 2] {
    [SEAT0_CARDS, SEAT1_CARDS].map(|d| d.iter().map(|c| c.parse().unwrap()).collect())
}

fn header(seat: usize) -> Value {
    entry(1, seat, ACCOUNT_A, ACCOUNT_B, Some(ACCOUNT_A))
}

fn run(raw: &[u8]) -> Result<api::replay::Decoded, String> {
    won(raw, None)
}

fn won(raw: &[u8], winner: Option<i16>) -> Result<api::replay::Decoded, String> {
    let [a, b] = decks();
    decode(&gzip(raw), &a, &b, winner)
}

fn uuid(s: &str) -> Uuid {
    s.parse().unwrap()
}

#[test]
fn decodes_a_synthetic_match() {
    let d = run(&srpl_messages(&header(1), &match_messages(1, true))).unwrap();
    assert_eq!(d.uploader_seat, 1);
    let buys: Vec<_> = d.shop_buys.iter().map(|b| (b.seat, b.idx, b.turn, b.card, b.tox)).collect();
    assert_eq!(
        buys,
        [
            (0, 0, 1, uuid(SEAT0_CARDS[0]), uuid(TOX[0])),
            (1, 0, 1, uuid(SEAT1_CARDS[1]), uuid(TOX[1])),
            (0, 1, 2, uuid(SEAT0_CARDS[0]), uuid(TOX[1])),
        ]
    );
    let talents: Vec<_> = d.talents.iter().map(|t| (t.seat, t.card, t.talent)).collect();
    assert_eq!(talents, [(1, uuid(SEAT1_CARDS[1]), 1), (1, uuid(SEAT1_CARDS[2]), 2)]);
    let damage: Vec<_> = d.damage.iter().map(|c| (c.seat, c.card, c.done, c.taken)).collect();
    let expected: Vec<_> = (0..2)
        .flat_map(|s| {
            [SEAT0_CARDS, SEAT1_CARDS][s].iter().map(move |c| {
                let (done, taken) = if s == 0 { (500, 300) } else { (150, 1000) };
                (s as i16, uuid(c), done, taken)
            })
        })
        .collect();
    assert_eq!(damage, expected);
    let hp: Vec<_> = d.hp.iter().map(|h| (h.seat, h.turn, h.hp)).collect();
    assert_eq!(hp, [(0, 1, 3200), (1, 1, 3600), (0, 2, 2800), (1, 2, 0)]);
}

type Window = (i16, i32, i32, String, Option<i16>, Option<Uuid>);

fn windows(d: &api::replay::Decoded) -> Vec<Window> {
    let mut list: Vec<Window> =
        d.windows.iter().map(|w| (w.seat, w.idx, w.turn, w.action.clone(), w.bought, w.banned)).collect();
    list.sort();
    list
}

fn talent_list(d: &api::replay::Decoded) -> Vec<(i16, Uuid, i16)> {
    let mut list: Vec<_> = d.talents.iter().map(|t| (t.seat, t.card, t.talent)).collect();
    list.sort();
    list
}

fn sorted<T: Ord>(mut list: Vec<T>) -> Vec<T> {
    list.sort();
    list
}

#[test]
fn decodes_the_game_end() {
    let w = |seat, idx, turn, action: &str, bought, banned| (seat, idx, turn, action.to_string(), bought, banned);
    let expected_windows = [
        w(0, 0, 1, "b", Some(0), None),
        w(0, 1, 2, "r", None, Some(uuid(TOX3))),
        w(0, 2, 2, "b", Some(1), None),
        w(1, 0, 1, "b", Some(1), None),
        w(1, 1, 2, "s", None, None),
    ];
    let expected_talents = sorted(vec![
        (0, uuid(SEAT0_CARDS[0]), 1),
        (0, uuid(SEAT0_CARDS[2]), 2),
        (1, uuid(SEAT1_CARDS[1]), 3),
        (1, uuid(SEAT1_CARDS[3]), 1),
    ]);
    for seat in [0, 1] {
        for winner in [Some(0), Some(1), None] {
            let ids = if seat == 0 { [ACCOUNT_A, ACCOUNT_B] } else { [ACCOUNT_B, ACCOUNT_A] };
            let header = entry(1, seat, ACCOUNT_A, ACCOUNT_B, winner.map(|w| ids[w]));
            let side = winner.unwrap_or(1);
            let d = won(&srpl_messages(&header, &end_messages(&header, side)), winner.map(|w| w as i16)).unwrap();
            let case = format!("seat {seat}, winner {winner:?}");
            let delta = |s: usize| Some(if s == side { 1 } else { -1 });
            let ends: Vec<_> = d.ends.iter().map(|e| (e.seat, e.stars_delta, e.first)).collect();
            assert_eq!(ends, [(0, delta(0), Some(false)), (1, delta(1), Some(true))], "{case}");
            assert_eq!(windows(&d), expected_windows, "{case}");
            assert_eq!(talent_list(&d), expected_talents, "{case}");
            assert_eq!(d.shop_buys.len(), 3, "{case}");
        }
    }
}

#[test]
fn game_end_without_valid_data() {
    let header = header(0);
    let ids = [ACCOUNT_A, ACCOUNT_B];
    let records = [(ACCOUNT_A, 1, "Winner"), (ACCOUNT_B, -1, "Loser")];
    let good = game_end(&records, &end_json(ids, 0, 1, false));
    let card_state = vec![(0, uuid(SEAT0_CARDS[1]), 1), (0, uuid(SEAT0_CARDS[2]), 2)];
    let unknown = "00000000-0000-4000-8000-0000000000ee";
    for bad in [
        [good.clone(), vec![0]].concat(),
        good[..good.len() - 1].to_vec(),
        game_end(&records, &end_json([ACCOUNT_A, unknown], 0, 1, false)),
        game_end(&records, &end_json([ACCOUNT_A, ACCOUNT_A], 0, 1, false)),
        game_end(&records, &json!({ "winner": ACCOUNT_A })),
        message(2001, &[]),
    ] {
        let mut messages = match_messages(0, true);
        messages.push(bad);
        let d = run(&srpl_messages(&header, &messages)).unwrap();
        assert!(d.ends.is_empty() && d.windows.is_empty());
        assert_eq!(talent_list(&d), sorted(card_state.clone()));
        assert_eq!((d.shop_buys.len(), d.damage.len(), d.hp.len()), (3, 8, 4));
    }
    let mut messages = match_messages(0, true);
    messages.push(game_end(&[(unknown, 2, "Winner")], &end_json(ids, 0, 0, false)));
    let d = run(&srpl_messages(&header, &messages)).unwrap();
    let ends: Vec<_> = d.ends.iter().map(|e| (e.seat, e.stars_delta, e.first)).collect();
    assert_eq!(ends, [(0, None, Some(true)), (1, None, Some(false))]);
}

fn with_end(end: Vec<u8>) -> Vec<u8> {
    let mut messages = match_messages(0, true);
    messages.push(end);
    srpl_messages(&header(0), &messages)
}

#[test]
fn game_end_limits() {
    let ids = [ACCOUNT_A, ACCOUNT_B];
    let records = [(ACCOUNT_A, 1, "Winner"), (ACCOUNT_B, -1, "Loser")];
    let window = |turn: i32, offers: usize| json!({ "turn": turn, "offers": vec![TOX[0]; offers], "action": "s", "bought": -1, "banned": "" });
    let shop = |windows: Vec<Value>| {
        let mut end = end_json(ids, 0, 1, false);
        end["matchStatsLoser"]["shop"] = json!(windows);
        game_end(&records, &end)
    };
    let fine = won(&with_end(shop(vec![window(1000, 3); 200])), Some(0)).unwrap();
    assert_eq!(fine.windows.len(), 3 + 200);
    let action = |action: &str| {
        let mut w = window(2, 3);
        w["action"] = json!(action);
        shop(vec![w])
    };
    let actions = won(
        &with_end(shop(
            ["b", "r", "s", "x"]
                .map(|a| {
                    json!({ "turn": 2, "offers": [TOX[0]],
        "action": a, "bought": 0, "banned": "" })
                })
                .to_vec(),
        )),
        Some(0),
    )
    .unwrap();
    assert_eq!(actions.windows.len(), 3 + 4);
    for bad in [
        action("\u{0}"),
        action("z"),
        action(""),
        action("bb"),
        shop(vec![window(2, 3); 201]),
        shop(vec![window(2, 4)]),
        shop(vec![window(1001, 3)]),
        shop(vec![window(-1, 3)]),
    ] {
        let d = won(&with_end(bad), Some(0)).unwrap();
        assert!(d.ends.is_empty() && d.windows.is_empty());
    }
}

#[test]
fn game_end_against_the_match_result() {
    let ids = [ACCOUNT_A, ACCOUNT_B];
    let end = end_json(ids, 0, 1, false);
    let good = game_end(&[(ACCOUNT_A, 2, "Winner"), (ACCOUNT_B, -1, "Loser")], &end);
    let d = won(&with_end(good.clone()), Some(1)).unwrap();
    assert!(d.ends.is_empty() && d.windows.is_empty());
    assert_eq!(talent_list(&d), sorted(vec![(0, uuid(SEAT0_CARDS[1]), 1), (0, uuid(SEAT0_CARDS[2]), 2)]));
    let deltas = |raw: Vec<u8>, result: Option<i16>| {
        won(&with_end(raw), result).unwrap().ends.iter().map(|e| e.stars_delta).collect::<Vec<_>>()
    };
    assert_eq!(deltas(good, Some(0)), [Some(2), Some(-1)]);
    let signs = game_end(&[(ACCOUNT_A, -1, "Winner"), (ACCOUNT_B, 1, "Loser")], &end);
    assert_eq!(deltas(signs.clone(), Some(0)), [None, None]);
    assert_eq!(deltas(signs, None), [Some(-1), Some(1)]);
    let range = game_end(&[(ACCOUNT_A, 6, "Winner"), (ACCOUNT_B, -6, "Loser")], &end);
    assert_eq!(deltas(range.clone(), Some(0)), [None, None]);
    assert_eq!(deltas(range, None), [None, None]);
}

#[test]
fn match_without_buys_or_talents() {
    let d = run(&srpl_messages(&header(1), &match_messages(0, false))).unwrap();
    assert!(d.shop_buys.is_empty() && d.talents.is_empty());
    assert_eq!(d.damage.len(), 8);
    assert_eq!(d.hp.len(), 4);
    let d = run(&srpl_messages(&header(0), &[states(&[])])).unwrap();
    assert!(d.shop_buys.is_empty() && d.talents.is_empty() && d.damage.is_empty() && d.hp.is_empty());
}

#[test]
fn errors() {
    let raw = srpl_messages(&header(0), &match_messages(0, true));
    let err = |raw: &[u8]| run(raw).err().unwrap_or_default();
    assert_eq!(err(&raw[..raw.len() - 3]), "replay is truncated");
    assert_eq!(err(&[raw.as_slice(), &[0]].concat()), "data after the last message");
    let mut wrong = header(0);
    wrong["MessageCount"] = json!(3);
    let messages = match_messages(0, true);
    let mut raw2 = srpl_raw(&wrong, 0);
    raw2.extend((messages.len() as u32).to_le_bytes());
    for p in &messages {
        raw2.extend([0; 4]);
        raw2.extend((p.len() as u32).to_le_bytes());
        raw2.extend(p);
    }
    assert_eq!(err(&raw2), "message count does not match the header");
    let mut v3 = raw.clone();
    v3[4] = 3;
    assert_eq!(err(&v3), "unsupported replay version");
    assert_eq!(err(b"XXXX"), "replay magic is not SRPL");
    let [a, b] = decks();
    assert_eq!(decode(b"not gzip", &a, &b, None).err().unwrap(), "replay is not valid gzip");
    let mut bad_buy = match_messages(0, true);
    bad_buy[3].pop();
    assert_eq!(err(&srpl_messages(&header(0), &bad_buy)), "invalid shop buy message");
    let mut bad_seat = header(0);
    bad_seat["Seat"] = json!(2);
    assert_eq!(err(&srpl_messages(&bad_seat, &[])), "replay Seat must be 0 or 1");
}

#[test]
fn no_panic_on_damaged_data() {
    let window = json!({ "turn": 1, "offers": [TOX[0]], "action": "b", "bought": 0, "banned": TOX[1] });
    let side = json!({ "shop": [window] });
    let end = json!({ "winner": ACCOUNT_A, "loser": ACCOUNT_B, "starter": ACCOUNT_B,
        "cardsWinner": [{ "id": SEAT0_CARDS[0], "talent": 1 }], "cardsLoser": [],
        "matchStatsWinner": side, "matchStatsLoser": side });
    let mut messages = match_messages(0, true);
    messages.push(game_end(&[(ACCOUNT_A, 1, "Winner")], &end));
    let raw = srpl_messages(&header(0), &messages);
    assert_eq!(run(&raw).unwrap().windows.len(), 2);
    for n in 0..raw.len() {
        assert!(run(&raw[..n]).is_err(), "prefix {n}");
        for flip in [0x80, 0xff] {
            let mut bad = raw.clone();
            bad[n] ^= flip;
            let _ = run(&bad);
        }
    }
}

async fn event_rows(pool: &PgPool) -> i64 {
    sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM shop_buys) + (SELECT count(*) FROM talent_picks)
             + (SELECT count(*) FROM card_damage) + (SELECT count(*) FROM hp_turns)
             + (SELECT count(*) FROM match_event_sources)",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn decode_error_keeps_the_upload(pool: PgPool) {
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let e = header(0);
    let res = upload(&app, &cookie, std::slice::from_ref(&e), &[("match-1.srpl".into(), srpl(&e))]).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(statuses(&res.body, "replays"), ["new"]);
    let (version, error): (Option<i32>, Option<String>) =
        sqlx::query_as("SELECT decoder_version, decode_error FROM replays").fetch_one(&pool).await.unwrap();
    assert_eq!((version, error.as_deref()), (Some(DECODER_VERSION), Some("message count does not match the header")));
    assert_eq!(event_rows(&pool).await, 0);
    assert_eq!(history(&app, &cookie).await[0]["hp"], json!([]));
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 0);
}

#[sqlx::test]
async fn backfill_decodes_old_and_new_blobs(pool: PgPool) {
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let e = header(0);
    upload(&app, &cookie, std::slice::from_ref(&e), &[("match-1.srpl".into(), match_srpl(&e))]).await;
    let full = event_rows(&pool).await;
    assert_eq!(full, 3 + 2 + 8 + 4 + 2);
    let hp = &history(&app, &cookie).await[0]["hp"];
    assert_eq!(*hp, json!([{ "turn": 1, "mine": 3200, "opponent": 3600 }, { "turn": 2, "mine": 2800, "opponent": 0 }]));
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 0);
    sqlx::query("DELETE FROM shop_buys").execute(&pool).await.unwrap();
    sqlx::query("UPDATE match_event_sources SET decoder_version = 0").execute(&pool).await.unwrap();
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 0);
    sqlx::query("UPDATE replays SET decoder_version = 0").execute(&pool).await.unwrap();
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 1);
    assert_eq!(event_rows(&pool).await, full);
    sqlx::query("UPDATE replays SET decoder_version = NULL").execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM match_event_sources").execute(&pool).await.unwrap();
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 1);
    assert_eq!(event_rows(&pool).await, full);
    let versions: Vec<i32> = sqlx::query_scalar(
        "SELECT decoder_version FROM replays UNION ALL SELECT decoder_version FROM match_event_sources
         UNION ALL SELECT decoder_version FROM shop_buys UNION ALL SELECT decoder_version FROM hp_turns",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(versions.iter().all(|&v| v == DECODER_VERSION));
}

async fn seat_values(pool: &PgPool, uid: &str) -> [Option<i32>; 4] {
    let row: (Option<i32>, Option<i32>, Option<i32>, Option<i32>) =
        sqlx::query_as("SELECT seat0_stars, seat1_stars, seat0_rank, seat1_rank FROM matches WHERE game_uid = $1")
            .bind(uid)
            .fetch_one(pool)
            .await
            .unwrap();
    [row.0, row.1, row.2, row.3]
}

#[sqlx::test]
async fn version_1_data_decodes_again(pool: PgPool) {
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let (first, second) = (header(0), entry(2, 1, ACCOUNT_A, ACCOUNT_B, Some(ACCOUNT_A)));
    let replays = [("match-1.srpl".into(), end_srpl(&first, 0)), ("match-2.srpl".into(), end_srpl(&second, 1))];
    upload(&app, &cookie, &[first, second], &replays).await;
    let ends = async || -> (i64, i64) {
        sqlx::query_as("SELECT (SELECT count(*) FROM game_ends), (SELECT count(*) FROM shop_windows)")
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    assert_eq!(ends().await, (4, 10));
    for sql in [
        "UPDATE replays SET decoder_version = 1",
        "UPDATE match_event_sources SET decoder_version = 1",
        "DELETE FROM game_ends",
        "DELETE FROM shop_windows",
        "UPDATE matches SET seat0_stars = NULL, seat1_stars = NULL, seat0_rank = NULL, seat1_rank = NULL",
        "UPDATE matches SET disputed = true WHERE game_uid = 'match-2'",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 2);
    assert_eq!(seat_values(&pool, "match-1").await, [Some(20), Some(20), Some(1), Some(1)]);
    assert_eq!(seat_values(&pool, "match-2").await, [None; 4]);
    assert_eq!(ends().await, (4, 10));
    let versions: Vec<i32> = sqlx::query_scalar(
        "SELECT decoder_version FROM replays UNION ALL SELECT decoder_version FROM match_event_sources
         UNION ALL SELECT decoder_version FROM game_ends UNION ALL SELECT decoder_version FROM shop_windows",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(versions.len(), 2 + 4 + 4 + 10);
    assert!(versions.iter().all(|&v| v == DECODER_VERSION));
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 0);
}

#[sqlx::test]
async fn header_backfill_after_a_body_error(pool: PgPool) {
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let first = header(0);
    let second = entry(2, 0, ACCOUNT_A, ACCOUNT_B, Some(ACCOUNT_A));
    let mut wrong_seat = second.clone();
    wrong_seat["Seat"] = json!(1);
    let replays = [("match-1.srpl".into(), srpl(&first)), ("match-2.srpl".into(), srpl(&wrong_seat))];
    upload(&app, &cookie, &[first, second], &replays).await;
    for sql in [
        "UPDATE replays SET decoder_version = 1, decode_error = NULL",
        "UPDATE matches SET seat0_stars = NULL, seat1_stars = NULL, seat0_rank = NULL, seat1_rank = NULL",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 2);
    let errors: Vec<Option<String>> =
        sqlx::query_scalar("SELECT decode_error FROM replays ORDER BY game_uid").fetch_all(&pool).await.unwrap();
    assert!(errors.iter().all(|e| e.as_deref() == Some("message count does not match the header")), "{errors:?}");
    assert_eq!(seat_values(&pool, "match-1").await, [Some(20), Some(20), Some(1), Some(1)]);
    assert_eq!(seat_values(&pool, "match-2").await, [None; 4]);
}

#[sqlx::test]
async fn game_end_stats(pool: PgPool) {
    let app = app(pool.clone());
    let (_, a) = user(&pool, "76561190000000001").await;
    let (_, b) = user(&pool, "76561190000000002").await;
    let mut e = header(0);
    e["AppVersion"] = json!("1.29");
    upload(&app, &a, std::slice::from_ref(&e), &[("match-1.srpl".into(), end_srpl(&e, 0))]).await;
    assert_eq!(sources(&pool).await.iter().map(|s| s.2).collect::<Vec<_>>(), [true, false]);
    assert_eq!((talents(&pool, 0).await, talents(&pool, 1).await), (2, 2));
    let get_ok = async |uri: &str| {
        let res = send(&app, get(uri, "")).await;
        assert_eq!(res.status, StatusCode::OK, "{uri}");
        res.body
    };

    let tox = get_ok("/api/stats/tox?version=1.29").await;
    assert_eq!(tox["games"], 2);
    let rows: Vec<Value> = tox["tox"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            json!([
                t["tox"],
                t["offered"],
                t["bought"],
                t["boughtGames"],
                t["boughtWinRate"],
                t["skippedGames"],
                t["skippedWinRate"],
                t["banned"],
                t["banRate"]
            ])
        })
        .collect();
    assert_eq!(
        rows,
        [
            json!([TOX[0], 5, 1, 1, 1.0, 1, 0.0, 0, 0.0]),
            json!([TOX[1], 5, 2, 2, 0.5, 0, null, 0, 0.0]),
            json!([TOX3, 5, 0, 0, null, 2, 0.5, 1, 0.5]),
        ]
    );
    assert_eq!((&tox["tox"][0]["pickRate"], &tox["tox"][0]["name"]), (&json!(0.2), &json!("Vitalheart")));
    let res = send(&app, get("/api/stats/tox", "")).await;
    assert_eq!(res.headers["cache-control"], "public, max-age=300");
    assert_eq!(get_ok("/api/stats/tox?version=1.29&minStars=21").await, json!({ "games": 0, "tox": [] }));
    assert_eq!(get_ok("/api/stats/tox?version=1.29&maxRank=100").await["games"], 2);
    let unknown = "00000000-0000-4000-8000-00000000abcd";
    sqlx::query(
        "INSERT INTO shop_windows (game_uid, seat, idx, turn, offers, action, bought, banned, decoder_version)
         VALUES ('match-1', 0, 50, 2, ARRAY[$1, $1, $1]::uuid[], 'b', 0, $1::uuid, 2)",
    )
    .bind(unknown)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(get_ok("/api/stats/tox?version=1.29").await, tox);

    let decks = get_ok("/api/stats/decks?version=1.29&sort=stars").await;
    let stars: Vec<(Value, Value)> =
        decks.as_array().unwrap().iter().map(|d| (d["starsPerGame"].clone(), d["starsGames"].clone())).collect();
    assert_eq!(stars, [(json!(1.0), json!(1)), (json!(-1.0), json!(1))]);
    let mut key = SEAT0_CARDS;
    key.sort();
    assert_eq!(decks[0]["cards"], json!(key));

    let body = json!({ "name": "D", "cards": SEAT1_CARDS, "talents": [0, 0, 0, 0] });
    let deck = send(&app, req("POST", "/api/decks", &b, Some(body))).await.body["id"].as_i64().unwrap();
    let detail = send(&app, get(&format!("/api/decks/{deck}"), &b)).await.body;
    let all = &detail["stats"]["all"];
    assert_eq!(
        [&all["starsPerGame"], &all["starsGames"], &all["firstGames"], &all["firstWinRate"]],
        [&json!(-1.0), &json!(1), &json!(1), &json!(0.0)]
    );
    assert_eq!([&all["secondGames"], &all["secondWinRate"]], [&json!(0), &json!(null)]);
    let body = json!({ "name": "E", "cards": SEAT0_CARDS, "talents": [0, 0, 0, 0] });
    let other = send(&app, req("POST", "/api/decks", &b, Some(body))).await.body["id"].as_i64().unwrap();
    sqlx::query("UPDATE decks SET status = 'public', published_at = now()").execute(&pool).await.unwrap();
    let list = get_ok("/api/decks?sort=stars").await;
    let order: Vec<(i64, Value, bool)> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["id"].as_i64().unwrap(), d["starsPerGame"].clone(), d.get("firstGames").is_some()))
        .collect();
    assert_eq!(order, [(other, json!(1.0), false), (deck, json!(-1.0), false)]);

    let replay = get_ok(&format!("/api/stats/cards/{}/replay?version=1.29", SEAT1_CARDS[3])).await;
    let talents = replay["talents"].as_array().unwrap();
    assert_eq!(talents.len(), 1);
    assert_eq!((&talents[0]["games"], &talents[0]["pickRate"]), (&json!(1), &json!(1.0)));
}

async fn sources(pool: &PgPool) -> Vec<(i16, Option<i64>, bool)> {
    sqlx::query_as("SELECT seat, user_id, own FROM match_event_sources ORDER BY seat").fetch_all(pool).await.unwrap()
}

async fn talents(pool: &PgPool, seat: i16) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM talent_picks WHERE seat = $1").bind(seat).fetch_one(pool).await.unwrap()
}

#[sqlx::test]
async fn stale_write_keeps_the_own_source(pool: PgPool) {
    let app = app(pool.clone());
    let (ua, a) = user(&pool, "76561190000000001").await;
    let (ub, b) = user(&pool, "76561190000000002").await;
    let seat0 = header(0);
    let seat1 = entry(1, 1, ACCOUNT_B, ACCOUNT_A, Some(ACCOUNT_A));
    upload(&app, &a, std::slice::from_ref(&seat0), &[]).await;
    upload(&app, &b, std::slice::from_ref(&seat1), &[]).await;
    let da = run(&srpl_messages(&seat0, &match_messages(0, true))).unwrap();
    let db = run(&srpl_messages(&seat1, &match_messages(1, true))).unwrap();
    let write = |seat, user, own, d| api::replay::write(&pool, "match-1", seat, user, own, d);
    assert!(write(0, ua, true, &da).await.unwrap());
    assert!(!write(0, ub, false, &db).await.unwrap());
    assert!(!write(0, ua, true, &da).await.unwrap());
    assert!(write(1, ua, false, &da).await.unwrap());
    assert!(!write(1, ua, false, &da).await.unwrap());
    assert!(write(1, ub, true, &db).await.unwrap());
    assert!(!write(1, ua, false, &da).await.unwrap());
    assert_eq!(sources(&pool).await, [(0, Some(ua), true), (1, Some(ub), true)]);
    assert_eq!((talents(&pool, 0).await, talents(&pool, 1).await), (2, 2));
    assert_eq!(event_rows(&pool).await, 3 + 4 + 8 + 4 + 2);
}

#[sqlx::test]
async fn backfill_skips_a_replay_that_adds_nothing(pool: PgPool) {
    let app = app(pool.clone());
    let (ua, a) = user(&pool, "76561190000000001").await;
    let (_, c) = user(&pool, "76561190000000003").await;
    let first = header(0);
    let account_c = "00000000-0000-4000-8000-00000000000c";
    let second = entry(1, 0, account_c, ACCOUNT_B, Some(account_c));
    upload(&app, &a, std::slice::from_ref(&first), &[("match-1.srpl".into(), match_srpl(&first))]).await;
    let res = upload(&app, &c, std::slice::from_ref(&second), &[("match-1.srpl".into(), match_srpl(&second))]).await;
    assert_eq!(statuses(&res.body, "replays"), ["new"]);
    let untried: i64 = sqlx::query_scalar("SELECT count(*) FROM replays WHERE decoder_version IS NULL")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(untried, 1);
    assert_eq!(sources(&pool).await, [(0, Some(ua), true), (1, Some(ua), false)]);
    assert_eq!(api::replay::decode_stored_replays(&pool).await.unwrap(), 0);
}

fn log_buys(save: &Path) -> HashMap<String, Vec<(Uuid, String)>> {
    let value = |line: &str, key: &str| {
        let start = line.find(key)? + key.len();
        Some(line[start..].split([' ', ',']).next().unwrap_or_default().to_string())
    };
    let mut out: HashMap<String, Vec<(Uuid, String)>> = HashMap::new();
    let mut current = String::new();
    for log in ["Player-prev.log", "Player.log"] {
        let text = String::from_utf8_lossy(&std::fs::read(save.join(log)).unwrap()).into_owned();
        for line in text.lines() {
            if let Some(start) = line.find("ConnectToGame uid=match-") {
                let digits: String = line[start + 24..].chars().take_while(char::is_ascii_digit).collect();
                current = format!("match-{digits}");
            } else if line.contains("OnInGameShopBuyItemResponse") {
                let card = value(line, "card=").and_then(|c| c.parse().ok()).expect("card id in a shop line");
                let equipped = value(line, "modificatorUID=").expect("modificatorUID in a shop line");
                out.entry(current.clone()).or_default().push((card, equipped));
            }
        }
    }
    out
}

#[sqlx::test]
#[ignore]
async fn real_samples(pool: PgPool) {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../samples/save/replays/api.crocodyle.fr"));
    let Some(dir) = std::fs::read_dir(root).ok().and_then(|mut d| d.next()).map(|d| d.unwrap().path()) else {
        eprintln!("sample folder is absent, skip");
        return;
    };
    let index = std::fs::read(dir.join("index.json")).unwrap();
    let mut replays = Vec::new();
    for f in std::fs::read_dir(&dir).unwrap() {
        let path = f.unwrap().path();
        if path.extension().is_some_and(|e| e == "srpl") {
            replays.push((path.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read(&path).unwrap()));
        }
    }
    let app = app(pool.clone());
    let (_, cookie) = user(&pool, "76561190000000001").await;
    let res = send(&app, upload_req(&cookie, &index, &replays)).await;
    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(statuses(&res.body, "replays"), ["new"; 10]);

    let (decoded, failed): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE decoder_version = $1 AND decode_error IS NULL),
             count(*) FILTER (WHERE decode_error IS NOT NULL) FROM replays",
    )
    .bind(DECODER_VERSION)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((decoded, failed), (10, 0));
    let counts: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM shop_buys), (SELECT count(*) FROM talent_picks),
             (SELECT count(*) FROM card_damage), (SELECT count(*) FROM hp_turns),
             (SELECT count(*) FROM match_event_sources)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    eprintln!("shop_buys, talent_picks, card_damage, hp_turns, match_event_sources: {counts:?}");
    assert_eq!(counts, (85, 36, 80, 252, 20));
    let sums: (i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT sum(hp) FROM hp_turns), (SELECT sum(done) FROM card_damage),
             (SELECT sum(taken) FROM card_damage), (SELECT sum(talent) FROM talent_picks),
             (SELECT sum(turn) FROM shop_buys)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(sums, (535_358, 47_285, 47_285, 47, 686));
    let ends: Vec<(String, i32, i32)> = sqlx::query_as(
        "SELECT m.game_uid, m.turn_count, max(h.turn) FROM matches m JOIN hp_turns h USING (game_uid)
         GROUP BY m.game_uid, m.turn_count",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(ends.len(), 10);
    for (uid, turns, last) in &ends {
        assert_eq!(turns, last, "last HP turn of {uid}");
    }

    let save = root.parent().unwrap().parent().unwrap();
    let log = log_buys(save);
    type Stored = (String, Vec<u8>, Vec<Uuid>, Vec<Uuid>, Option<i16>);
    let stored: Vec<Stored> = sqlx::query_as(
        "SELECT r.game_uid, r.data, m.seat0_cards, m.seat1_cards, m.winner_seat
         FROM replays r JOIN matches m USING (game_uid)",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let (mut lines, mut equal) = (0, 0);
    for (uid, data, seat0, seat1, winner) in stored {
        let d = decode(&data, &seat0, &seat1, winner).unwrap();
        let buys: Vec<(Uuid, String)> = d.shop_buys.iter().map(|b| (b.card, b.equipped.clone())).collect();
        let expected = log.get(&uid).cloned().unwrap_or_default();
        lines += expected.len();
        equal += buys.iter().zip(&expected).filter(|(a, b)| a == b).count();
        assert!(buys == expected, "{uid}: {} decoded buys, {} log buys", buys.len(), expected.len());
    }
    eprintln!("log buys: {equal} of {lines} equal");
    assert_eq!((lines, equal), (85, 85));

    let opponent_talents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM talent_picks t JOIN uploads u ON u.game_uid = t.game_uid AND u.seat <> t.seat",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(opponent_talents > 0);
    let deltas: Vec<Option<i32>> =
        sqlx::query_scalar("SELECT stars_delta FROM game_ends").fetch_all(&pool).await.unwrap();
    assert_eq!(deltas.len(), 20);
    assert!(deltas.iter().all(|d| d.is_some_and(|d| (-1..=2).contains(&d))), "{deltas:?}");
    let (mut seats, mut windows) = (0, 0);
    for f in std::fs::read_dir(&dir).unwrap() {
        let path = f.unwrap().path();
        if path.extension().is_none_or(|e| e != "srpl") {
            continue;
        }
        let (header, messages) = parse_srpl(&gunzip(&std::fs::read(&path).unwrap()));
        let uid = header["GameUid"].as_str().unwrap();
        let seat = header["Seat"].as_i64().unwrap() as i16;
        let seat_of = |id: &Value| if *id == header["AccountId"] { seat } else { 1 - seat };
        let kind = |p: &[u8]| u16::from_le_bytes([p[0], p[1]]);
        let first_turn = messages.iter().find(|(_, p)| kind(p) == 2003).unwrap();
        let starter = i32::from_le_bytes(first_turn.1[2..6].try_into().unwrap()) as i16;
        let end = &messages.iter().find(|(_, p)| kind(p) == 2001).unwrap().1;
        let open = [b'{', 0, b'"', 0];
        let at = end.windows(4).position(|w| w == open).unwrap();
        let units = u32::from_le_bytes(end[at - 4..at].try_into().unwrap()) as usize;
        let text: Vec<u16> =
            end[at..at + 2 * units].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let json: Value = serde_json::from_str(&String::from_utf16(&text).unwrap()).unwrap();
        assert_eq!(seat_of(&json["starter"]), starter, "{uid}");
        for side in ["Winner", "Loser"] {
            let s = seat_of(&json[side.to_lowercase()]);
            let stats = &json[format!("matchStats{side}")];
            let shop = stats["shop"].as_array().unwrap();
            let actions = |a: &str| shop.iter().filter(|w| w["action"] == a).count() as i64;
            let row: (i64, i64, i64, i64, Option<bool>) = sqlx::query_as(
                "SELECT (SELECT count(*) FROM shop_windows WHERE game_uid = $1 AND seat = $2),
                     (SELECT count(*) FROM shop_windows WHERE game_uid = $1 AND seat = $2 AND action = 'r'),
                     (SELECT count(*) FROM shop_windows WHERE game_uid = $1 AND seat = $2 AND action = 'b'),
                     (SELECT count(*) FROM shop_buys WHERE game_uid = $1 AND seat = $2),
                     (SELECT first FROM game_ends WHERE game_uid = $1 AND seat = $2)",
            )
            .bind(uid)
            .bind(s)
            .fetch_one(&pool)
            .await
            .unwrap();
            let expected = (shop.len() as i64, stats["rerolls"].as_i64().unwrap(), actions("b"), actions("b"));
            assert_eq!((row.0, row.1, row.2, row.3), expected, "{uid} seat {s}");
            assert_eq!(actions("r"), row.1, "{uid} seat {s}");
            assert_eq!(row.4, Some(s == starter), "{uid} seat {s}");
            seats += 1;
            windows += row.0;
        }
    }
    eprintln!("game end: {seats} seats, {windows} shop windows, {opponent_talents} opponent talents");
    assert_eq!((seats, windows), (20, 177));
}
