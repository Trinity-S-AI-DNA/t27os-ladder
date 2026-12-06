-- Give the treasure hunt a memory, an order, and ten checkpoints.
--
-- The quest shipped with a working QR scanner and a server that could verify a
-- token, and then threw the answer away. Progress lived in a `use_signal(0u8)`
-- in the browser (`src/ui/game/quest.rs`), so closing the Mini App reset a
-- half-finished hunt to zero. There was no table to write it to.
--
-- Three consequences followed from that single gap, and this migration removes
-- the cause of all three:
--
--   1. No replay protection. One printed QR could be scanned forever, because
--      "have I seen this before" had nowhere to be recorded.
--   2. No order. The front end drew checkpoint N+1 as the next one, but the
--      server had no idea which checkpoint any row was — `location_quest_locations`
--      had no ordering column at all, only `ORDER BY id`.
--   3. No link between the checkpoints the user saw and the rows that hold the
--      QR tokens. The five points in the UI were hardcoded i18n strings; the
--      tokens lived in the database. A scan was verified against the database
--      and then counted against the hardcoded list.

-- `sequence_order` is the position in the hunt, 1..N. Zero means "not part of
-- the ordered hunt" — a standalone location that can be scanned at any time.
-- That is the safe default for the rows that already exist: switching them on
-- would silently insert them into the middle of a hunt nobody designed.
--
-- `name_en` / `description_en` follow the project's bilingual convention
-- (migration 016): nullable English alongside the Russian, resolved through
-- `localized()` at render time, falling back to Russian when absent.
--
-- `slug` is a stable natural key, and it exists for the seed below rather than
-- for the application. `id` is a SERIAL: it is not stable across environments,
-- so a seed keyed on `id` would target a different row on staging than on
-- production.
ALTER TABLE location_quest_locations
    ADD COLUMN IF NOT EXISTS sequence_order  INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS name_en         TEXT,
    ADD COLUMN IF NOT EXISTS description_en  TEXT,
    ADD COLUMN IF NOT EXISTS slug            TEXT;

-- Partial unique index rather than a UNIQUE constraint on the column: every
-- pre-existing row has `slug IS NULL`, and Postgres would treat those NULLs as
-- distinct under a plain UNIQUE anyway, but being explicit documents that only
-- seeded rows carry a slug.
CREATE UNIQUE INDEX IF NOT EXISTS location_quest_locations_slug_uniq
    ON location_quest_locations (slug)
    WHERE slug IS NOT NULL;

-- One row per (person, checkpoint) — the UNIQUE constraint *is* the replay
-- protection, not a defensive afterthought. The scan endpoint inserts with
-- ON CONFLICT DO NOTHING inside a transaction and reads `rows_affected` to
-- decide whether this scan was new; a second scan of the same QR affects zero
-- rows and therefore cannot advance progress or pay a reward twice.
--
-- `telegram_id` is the identity everywhere else in this schema (there is no
-- `users` table — see migration 073), so it is the identity here too.
CREATE TABLE IF NOT EXISTS user_quest_progress (
    id          SERIAL PRIMARY KEY,
    telegram_id BIGINT      NOT NULL,
    location_id INTEGER     NOT NULL REFERENCES location_quest_locations(id) ON DELETE CASCADE,
    scanned_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (telegram_id, location_id)
);

-- The read path is always "this person's progress", never "everyone who
-- cleared checkpoint 7", so the index goes on `telegram_id`. The UNIQUE
-- constraint above already provides a (telegram_id, location_id) index, but
-- that one is not usable for the ordered progress count when the planner
-- wants only the leading column — in practice it is, and this index is here
-- because the join in the progress endpoint also filters on it. Keep one.
CREATE INDEX IF NOT EXISTS user_quest_progress_telegram_idx
    ON user_quest_progress (telegram_id);

-- ── Seed: the ten checkpoints of the pirate hunt ─────────────────────────
--
-- This project's migration runner re-executes every migration on every boot
-- (there is no tracking table — see `Database::run_migrations`). A seed that
-- is not self-gating therefore resurrects rows an admin deleted and overwrites
-- edits an admin made, on every single redeploy. That has already happened
-- once here, with the strain seed in migration 008.
--
-- So: insert only when the slug is absent. An admin who renames a checkpoint,
-- moves it, or deactivates it keeps their change forever, because the row
-- still exists and the slug still matches. Nothing below is an UPDATE.
INSERT INTO location_quest_locations
    (slug, name, name_en, description, description_en, category, sequence_order, is_active, is_final)
SELECT v.slug, v.name, v.name_en, v.description, v.description_en, 'pirate-quest', v.seq, true, v.is_final
FROM (VALUES
    ('pq-01', 'Точка 1: Сливовый залив',      'Point 1: Plum Bay',
              'Начало пути. Найди метку у воды и отсканируй QR.',
              'Where the trail begins. Find the mark by the water and scan the QR.', 1, false),
    ('pq-02', 'Точка 2: Тихая гавань',        'Point 2: Quiet Harbour',
              'Лодки спят. Метка — там, где швартуются.',
              'The boats are asleep. The mark is where they moor.', 2, false),
    ('pq-03', 'Точка 3: Холм джунглей',       'Point 3: Jungle Hill',
              'Вверх по тропе. Наверху ждёт третья метка.',
              'Up the trail. The third mark waits at the top.', 3, false),
    ('pq-04', 'Точка 4: Пиратская бухта',     'Point 4: Pirate Cove',
              'Здесь прятали добычу. Теперь здесь прячут QR.',
              'They hid the loot here. Now they hide the QR here.', 4, false),
    ('pq-05', 'Точка 5: Водопад',             'Point 5: The Waterfall',
              'Шум воды слышно раньше, чем видно метку.',
              'You hear the water long before you see the mark.', 5, false),
    ('pq-06', 'Точка 6: Старый маяк',         'Point 6: The Old Lighthouse',
              'Он больше не светит, но всё ещё указывает путь.',
              'It no longer shines, but it still points the way.', 6, false),
    ('pq-07', 'Точка 7: Рынок',               'Point 7: The Market',
              'Среди прилавков — метка. Спроси, если не найдёшь.',
              'A mark among the stalls. Ask, if you cannot find it.', 7, false),
    ('pq-08', 'Точка 8: Смотровая скала',     'Point 8: Viewpoint Rock',
              'Весь остров как на ладони. Восьмая метка — у края.',
              'The whole island at a glance. The eighth mark is at the edge.', 8, false),
    ('pq-09', 'Точка 9: Секретный пляж',      'Point 9: The Secret Beach',
              'Предпоследняя. Дальше — только сокровище.',
              'The second to last. After this, only the treasure.', 9, false),
    ('pq-10', 'Точка 10: Сундук',             'Point 10: The Chest',
              'Финал. Отсканируй — и награда твоя.',
              'The end of the hunt. Scan it, and the reward is yours.', 10, true)
) AS v(slug, name, name_en, description, description_en, seq, is_final)
WHERE NOT EXISTS (
    SELECT 1 FROM location_quest_locations existing WHERE existing.slug = v.slug
);
