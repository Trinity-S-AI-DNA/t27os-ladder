-- 082_good_time_agency.sql: Good Time Agency schema extensions
-- Quests, secret events, hidden locations, places catalogue

-- 1️⃣  Mark events as secret / need manual confirmation
ALTER TABLE events ADD COLUMN IF NOT EXISTS is_secret           BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE events ADD COLUMN IF NOT EXISTS confirmation_required BOOLEAN NOT NULL DEFAULT FALSE;

-- 2️⃣  Hidden‑location support
ALTER TABLE events ADD COLUMN IF NOT EXISTS hidden_location     BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE events ADD COLUMN IF NOT EXISTS location_lat        DOUBLE PRECISION;
ALTER TABLE events ADD COLUMN IF NOT EXISTS location_lon        DOUBLE PRECISION;

-- 3️⃣  Booking status for secret events (add pending_confirmation)
ALTER TABLE event_bookings DROP CONSTRAINT IF EXISTS event_bookings_status;
ALTER TABLE event_bookings ADD CONSTRAINT event_bookings_status
    CHECK (status IN ('confirmed','cancelled','waitlisted','pending_confirmation'));

-- 4️⃣  Places catalogue (reusable geographic way‑points)
CREATE TABLE IF NOT EXISTS places (
    id               VARCHAR(36) PRIMARY KEY DEFAULT gen_random_uuid(),
    name             VARCHAR(200) NOT NULL,
    name_en          VARCHAR(200),
    description      TEXT,
    description_en   TEXT,
    lat              DOUBLE PRECISION NOT NULL,
    lon              DOUBLE PRECISION NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5️⃣  Reference a place from an event (many‑to‑one, nullable)
ALTER TABLE events ADD COLUMN IF NOT EXISTS place_id VARCHAR(36)
    REFERENCES places(id) ON DELETE SET NULL;

-- 6️⃣  Associate events with quests (one event may belong to a quest storyline)
CREATE TABLE IF NOT EXISTS event_quests (
    id               VARCHAR(36) PRIMARY KEY DEFAULT gen_random_uuid(),
    event_id         VARCHAR(36) NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    quest_name       VARCHAR(200) NOT NULL,
    quest_name_en    VARCHAR(200),
    checkpoint_order INTEGER NOT NULL DEFAULT 0,
    UNIQUE(event_id, quest_name)
);


-- 7️⃣  Quests catalogue ("Квесты по острову"): quad bike routes, secret
--     beaches, treasure hunts. Booking reuses the events flow via a
--     dedicated quest_bookings table so quests stay independent of events.
CREATE TABLE IF NOT EXISTS quests (
    id               VARCHAR(36) PRIMARY KEY DEFAULT gen_random_uuid(),
    title            VARCHAR(200) NOT NULL,
    title_en         VARCHAR(200),
    description      TEXT NOT NULL,
    description_en   TEXT,
    duration_minutes INTEGER NOT NULL DEFAULT 120,
    difficulty       VARCHAR(20) NOT NULL DEFAULT 'easy',
    price_baht       NUMERIC(10,2),
    image_url        TEXT,
    photos           JSONB NOT NULL DEFAULT '[]',
    conditions       TEXT,
    conditions_en    TEXT,
    meeting_point    TEXT,
    max_seats        INTEGER,
    is_active        BOOLEAN NOT NULL DEFAULT TRUE,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 8️⃣  Quest applications: organizer-confirmed like secret events.
CREATE TABLE IF NOT EXISTS quest_bookings (
    id               VARCHAR(36) PRIMARY KEY DEFAULT gen_random_uuid(),
    quest_id         VARCHAR(36) NOT NULL REFERENCES quests(id) ON DELETE CASCADE,
    telegram_id      BIGINT NOT NULL,
    seats            INTEGER NOT NULL DEFAULT 1,
    status           VARCHAR(30) NOT NULL DEFAULT 'confirmed'
        CHECK (status IN ('confirmed','cancelled','pending_confirmation')),
    idempotency_key  VARCHAR(120) UNIQUE,
    username         TEXT,
    first_name       TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(quest_id, telegram_id)
);
