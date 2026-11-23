ALTER TABLE matches ADD COLUMN seat0_rank integer CHECK (seat0_rank > 0),
    ADD COLUMN seat1_rank integer CHECK (seat1_rank > 0);

CREATE TABLE game_ends (
    game_uid text NOT NULL REFERENCES matches (game_uid) ON DELETE CASCADE,
    seat smallint NOT NULL CHECK (seat IN (0, 1)),
    stars_delta integer,
    first boolean,
    decoder_version integer NOT NULL,
    PRIMARY KEY (game_uid, seat)
);

CREATE TABLE shop_windows (
    game_uid text NOT NULL REFERENCES matches (game_uid) ON DELETE CASCADE,
    seat smallint NOT NULL CHECK (seat IN (0, 1)),
    idx integer NOT NULL,
    turn integer NOT NULL,
    offers uuid[] NOT NULL,
    action char(1) NOT NULL,
    bought smallint,
    banned uuid,
    decoder_version integer NOT NULL,
    PRIMARY KEY (game_uid, seat, idx)
);

CREATE OR REPLACE VIEW deck_results AS
SELECT m.game_uid, m.app_version, r.deck_key, r.win, m.end_utc, least(m.seat0_stars, m.seat1_stars) AS stars, r.seat,
    r.rank
FROM matches m
CROSS JOIN LATERAL (VALUES
    (array_sort(m.seat0_cards), m.winner_seat IS NOT DISTINCT FROM 0, 0::smallint, m.seat0_rank),
    (array_sort(m.seat1_cards), m.winner_seat IS NOT DISTINCT FROM 1, 1::smallint, m.seat1_rank)
) AS r (deck_key, win, seat, rank)
WHERE m.game_mode = 10 AND NOT m.is_ai AND NOT m.disputed
    AND array_sort(m.seat0_cards) <> array_sort(m.seat1_cards);
