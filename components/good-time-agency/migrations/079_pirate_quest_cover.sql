-- A cover image for the hunt itself, distinct from the per-stage photos.
--
-- The stages already carry `photo_url`, but those are pictures of places a
-- player has not reached yet — none of them can advertise the hunt without
-- giving a location away. The card that invites someone in needs one image
-- that belongs to the hunt as a whole, next to its title.

ALTER TABLE pirate_quest_config
    ADD COLUMN IF NOT EXISTS cover_image_url TEXT NOT NULL DEFAULT '';
