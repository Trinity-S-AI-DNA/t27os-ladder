-- «Пиратский квест»: a physical treasure hunt with N sequential stages.
--
-- Each stage is a sign somewhere on Phangan carrying a printed QR that encodes
-- `t.me/<bot>?start=pq_<token>`. A player scans them in order; progress lives
-- here rather than in the browser, so closing the Mini App halfway through an
-- afternoon does not reset the hunt. Finishing every active stage mints one
-- prize code, which staff redeem from the admin panel or with `/prize`.
--
-- This is deliberately a separate set of tables from `location_quest_locations`
-- (migration 077). That one is a flat set of scannable places with no config,
-- no per-stage story, no images and no prize; grafting five more concerns onto
-- it would have made one table that means two things. The `pirate_quest_`
-- prefix keeps the two hunts from colliding, and the old endpoints keep working
-- untouched.

CREATE TABLE IF NOT EXISTS pirate_quest_config (
    -- Single row. The CHECK is what makes it a singleton: there is one hunt,
    -- and `WHERE id = 1` is then always correct rather than merely usually.
    id                INTEGER      PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    is_enabled        BOOLEAN      NOT NULL DEFAULT FALSE,
    title             TEXT         NOT NULL DEFAULT '',
    subtitle          TEXT         NOT NULL DEFAULT '',
    prize_title       TEXT         NOT NULL DEFAULT '',
    prize_description TEXT         NOT NULL DEFAULT '',
    prize_instruction TEXT         NOT NULL DEFAULT '',
    updated_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Off by default: a half-configured hunt that answers scans is worse than one
-- that says it is not open yet.
INSERT INTO pirate_quest_config (id) VALUES (1) ON CONFLICT (id) DO NOTHING;

CREATE TABLE IF NOT EXISTS pirate_quest_stages (
    id              BIGSERIAL     PRIMARY KEY,
    stage_order     INTEGER       NOT NULL,
    qr_token        TEXT          NOT NULL,
    name            TEXT          NOT NULL,
    description     TEXT          NOT NULL DEFAULT '',
    hint            TEXT          NOT NULL DEFAULT '',
    success_message TEXT          NOT NULL DEFAULT '',
    photo_url       TEXT          NOT NULL DEFAULT '',
    map_image_url   TEXT          NOT NULL DEFAULT '',
    lat             DOUBLE PRECISION,
    lon             DOUBLE PRECISION,
    map_url         TEXT          NOT NULL DEFAULT '',
    is_active       BOOLEAN       NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    -- DEFERRABLE so an admin reordering stages can swap two positions inside
    -- one transaction. A plain UNIQUE would reject the intermediate state where
    -- two rows momentarily share a position, forcing a park-at-negative dance.
    CONSTRAINT uq_pirate_quest_stages_order UNIQUE (stage_order)
        DEFERRABLE INITIALLY IMMEDIATE,
    CONSTRAINT uq_pirate_quest_stages_token UNIQUE (qr_token)
);

CREATE INDEX IF NOT EXISTS idx_pirate_quest_stages_active_order
    ON pirate_quest_stages (stage_order) WHERE is_active;

CREATE TABLE IF NOT EXISTS pirate_quest_progress (
    telegram_id BIGINT       NOT NULL,
    stage_id    BIGINT       NOT NULL
        REFERENCES pirate_quest_stages (id) ON DELETE CASCADE,
    scanned_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    -- The primary key *is* the replay protection. A second scan of the same
    -- printed QR hits ON CONFLICT DO NOTHING, affects zero rows, and therefore
    -- cannot advance anyone or pay anything twice.
    PRIMARY KEY (telegram_id, stage_id)
);

CREATE INDEX IF NOT EXISTS idx_pirate_quest_progress_telegram
    ON pirate_quest_progress (telegram_id);

CREATE TABLE IF NOT EXISTS pirate_quest_prizes (
    code        TEXT         PRIMARY KEY,
    -- One prize per person, enforced here rather than in the handler: two
    -- browser tabs finishing the last stage at the same moment both try to
    -- insert, one wins, and both then read back the same code.
    telegram_id BIGINT       NOT NULL UNIQUE,
    issued_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    redeemed_at TIMESTAMPTZ,
    -- Which admin handed it over, from either redemption path. One audit trail.
    redeemed_by BIGINT
);

-- Partial index on the only question staff ever ask of this table: what do we
-- still owe? Issued minus redeemed is the outstanding liability.
CREATE INDEX IF NOT EXISTS idx_pirate_quest_prizes_outstanding
    ON pirate_quest_prizes (issued_at) WHERE redeemed_at IS NULL;
