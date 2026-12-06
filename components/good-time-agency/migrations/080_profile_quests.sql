-- Profile quests: any number of admin-authored stories, each unlocked stage by
-- stage with a code word. This deliberately does not reuse `pirate_quest_*`:
-- the latter is one physical QR hunt with prize issuance and printed signs.

CREATE TABLE IF NOT EXISTS profile_quests (
    id          BIGSERIAL    PRIMARY KEY,
    title       TEXT         NOT NULL,
    description TEXT         NOT NULL DEFAULT '',
    image_url   TEXT         NOT NULL DEFAULT '',
    is_published BOOLEAN     NOT NULL DEFAULT FALSE,
    sort_order  INTEGER      NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_profile_quests_published_order
    ON profile_quests (sort_order, id) WHERE is_published;

CREATE TABLE IF NOT EXISTS profile_quest_stages (
    id          BIGSERIAL    PRIMARY KEY,
    quest_id    BIGINT       NOT NULL REFERENCES profile_quests(id) ON DELETE CASCADE,
    stage_order INTEGER      NOT NULL,
    title       TEXT         NOT NULL,
    body        TEXT         NOT NULL DEFAULT '',
    image_url   TEXT         NOT NULL DEFAULT '',
    -- HMAC-SHA256(normalised word, BOT_TOKEN). The panel can replace a word,
    -- but neither its GET response nor a database read exposes the original.
    code_hash   TEXT         NOT NULL,
    is_active   BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_profile_quest_stage_order UNIQUE (quest_id, stage_order)
        DEFERRABLE INITIALLY IMMEDIATE
);

CREATE INDEX IF NOT EXISTS idx_profile_quest_stages_active_order
    ON profile_quest_stages (quest_id, stage_order) WHERE is_active;

CREATE TABLE IF NOT EXISTS profile_quest_progress (
    telegram_id BIGINT       NOT NULL,
    quest_id    BIGINT       NOT NULL REFERENCES profile_quests(id) ON DELETE CASCADE,
    stage_id    BIGINT       NOT NULL REFERENCES profile_quest_stages(id) ON DELETE CASCADE,
    completed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (telegram_id, stage_id)
);

CREATE INDEX IF NOT EXISTS idx_profile_quest_progress_player_quest
    ON profile_quest_progress (telegram_id, quest_id, completed_at);
