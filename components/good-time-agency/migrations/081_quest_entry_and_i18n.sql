-- Quest entry gate + bilingual content. Two things the panel asked for once
-- the first quests shipped:
--
--   1. A quest itself may be closed: the guest types a code word to *enter*
--      it, the same interaction the stages already use. `unlock_code_hash`
--      empty = open to everyone, which is every quest created before this
--      migration. Entries land in `profile_quest_entries` so progress rows
--      keep meaning exactly "a stage's content was revealed".
--
--   2. Quest text in two languages. The Russian columns stay canonical;
--      empty `*_en` falls back to them (same contract as the catalog).

ALTER TABLE profile_quests
    ADD COLUMN IF NOT EXISTS unlock_code_hash TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS title_en TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS description_en TEXT NOT NULL DEFAULT '';

ALTER TABLE profile_quest_stages
    ADD COLUMN IF NOT EXISTS title_en TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS body_en TEXT NOT NULL DEFAULT '';

CREATE TABLE IF NOT EXISTS profile_quest_entries (
    telegram_id BIGINT      NOT NULL,
    quest_id    BIGINT      NOT NULL REFERENCES profile_quests(id) ON DELETE CASCADE,
    entered_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (telegram_id, quest_id)
);

CREATE INDEX IF NOT EXISTS idx_profile_quest_entries_quest
    ON profile_quest_entries (quest_id);
