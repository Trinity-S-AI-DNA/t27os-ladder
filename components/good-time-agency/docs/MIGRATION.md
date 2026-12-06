# Moving the app to another host

A runbook for taking woody-weed-bot off its current host (Railway project
`woody`) and standing it up somewhere else with a short, bounded outage.

The 2026-10-18 snapshot lives outside the repository at
`~/woody-backup-20261018/` and carries its own `RESTORE.md`. This document is
the *procedure*; that one is the *inventory of one particular snapshot*.

Four things have to move, and only four: the **repository**, the **database**,
the **media objects**, and the **configuration**. Everything else is rebuilt.

---

## 1. Before cutover day

**Lower the DNS TTL** on the public hostname to 60 s at least a day ahead, so
the switch is a minute and not an hour.

**Rotate, do not copy, the secrets.** `BOT_TOKEN`, `ADMIN_PASSWORD` and the
Postgres password should be new values typed straight into the new host's
variable editor. A secret that travels through a terminal, a file or a chat
window is a secret you no longer control. Copying also means the old host can
keep answering Telegram's `getUpdates` after the move — which is the single
most common way a migration ends with two bots fighting over one token
(`Api(TerminatedByOtherGetUpdates)`).

**Take a rehearsal snapshot and restore it** to the new host while the old one
is still live. Everything below should be executed once as a drill, with no
downtime, so cutover day runs commands that have already worked.

### Repository — bundle only what GitHub does not have

The full-history bundle is ~424 MB because `dist/` build output has been
committed on every frontend deploy. GitHub already holds every pushed branch,
so the bundle only needs to carry what is local:

```bash
git bundle create local-only.bundle --all --not --remotes=origin
```

That is a few MB. Clone from `gHashTag/woody-weed-bot` on the new machine and
`git fetch local-only.bundle '*:*'` for anything that never left the laptop
(including `git stash list` entries, which `--all` does not include — commit
them to a throwaway branch first if they matter). Keep a full-history bundle
only if GitHub itself is part of what you are migrating away from.

Uncommitted work in the tree goes separately:

```bash
git diff > uncommitted-tracked.patch
git status --porcelain=v1 > worktree-state.txt
```

### Database — custom format, parallel restore

Plain SQL through `psql` is single-threaded and unrecoverable halfway. Use the
custom format:

```bash
pg_dump -Fc -Z6 --no-owner --no-privileges "$OLD_DATABASE_URL" -f woody.dump
pg_restore -j4 --no-owner --no-privileges -d "$NEW_DATABASE_URL" woody.dump
```

`--no-owner --no-privileges` matters: the new host's database role will not be
named like the old one, and without these flags the restore fails on every
`ALTER ... OWNER TO`. `-j4` cuts the restore to minutes.

Record what a correct restore looks like *before* restoring:

```bash
psql "$OLD_DATABASE_URL" -Atc "
  select relname, n_live_tup from pg_stat_user_tables order by relname" > row-counts.txt
```

Then compare the same query on the new database. The app's migration runner
tracks applied migrations in `_schema_migrations`, so it will not re-run
anything over a restored dump — but confirm that table arrived, or the first
boot will try to replay all 83 migrations.

### Media — sync twice

```bash
aws s3 sync "s3://$OLD_BUCKET/" ./media-bucket/ --endpoint-url "$OLD_S3_ENDPOINT"
aws s3 sync ./media-bucket/ "s3://$NEW_BUCKET/" --endpoint-url "$NEW_S3_ENDPOINT"
```

Keep the `uploads/...` key layout byte-for-byte: the database stores full URLs
built from `S3_PUBLIC_URL`, so a changed prefix silently breaks every photo.
If the public host must change, rewrite the stored URLs in the same transaction
window as the final sync, never before.

A large sync can be killed by a timeout; `aws s3 sync` is resumable, so just
run it again — it copies only what is missing. Afterwards remove the temp
fragments it leaves behind:

```bash
find ./media-bucket -type f -regex '.*\.[0-9a-fA-F]\{8\}$' -delete
shasum -a 256 $(find ./media-bucket -type f) > media-sha256.txt
```

Verify by the bucket's own listing (object count **and** total bytes), not by
`du` — local filesystem block sizes will not match.

---

## 2. Cutover

In this order. Steps 2–4 are the outage; on the rehearsed path they are under
fifteen minutes.

1. **Announce** the window. Orders in flight are the thing that hurts.
2. **Stop writes on the old host**: scale the app service to zero replicas.
   This also stops the Telegram long-poll, which is what frees the token.
3. **Final delta**: re-run the database dump/restore and the media sync. Both
   are now small — only what changed since the rehearsal.
4. **Point the world at the new host**: set the new `WEB_APP_URL`, update the
   Mini App URL at BotFather, switch DNS, and set the new (rotated) `BOT_TOKEN`
   on the new host only.
5. **Verify** (below) before telling anyone it is done.
6. **Leave the old host up, scaled to zero, for 48 hours.** It is the rollback.
   Delete volumes only after that window — and after the public TCP proxy on
   the old Postgres is gone, which is a standing item regardless of the move.

## 3. Verification — the move is not done until all of this passes

- `curl -s https://<new-host>/version.txt` returns the hash of the JS bundle
  referenced by the deployed `dist/index.html` — not the previous one.
- Row counts match `row-counts.txt` table by table.
- Every media URL the database references resolves. Collect the distinct
  `/uploads/...` paths from the catalog, event, strain and quest tables and
  `curl -I` each one; at the last snapshot there were 258 and all resolved.
- Browser smoke test, which is the only check that actually loads the WASM:
  `CHROME_BIN=/Applications/BrowserOS.app/Contents/MacOS/BrowserOS python3 scripts/cdp_smoke.py https://<new-host> WOODY`
  must report zero console errors. `cargo` and `trunk` only compile — they
  never run the glue, so a module-load error passes every green check.
- Open the Mini App from Telegram (not a browser): initData HMAC is signed
  against the bot token, so a rotated token with a stale deploy shows
  "Войдите в Telegram WebApp заново".
- Place a test order end to end, and log into the admin panel.
- The bot answers in Telegram. If it does not, something still holds the token.

## 4. What the new host needs

`Dockerfile` is multi-stage and **copies** `dist/` rather than building it, so
the frontend ships from the committed bundle: a frontend change needs
`./scripts/build-frontend.sh`, a bump of `DIST_CACHE_BUST`, and `dist/`
committed. The build context is trimmed by `.dockerignore` — in particular
`dist/assets/`, which Trunk duplicates from the root `assets/` tree and which
nothing ever serves.

Configuration, fail-fast required: `BOT_TOKEN`, `DATABASE_URL`, `ADMIN_IDS`,
`ADMIN_PASSWORD`, `WEB_APP_URL`. Optional and feature-gated: `GLM_API_KEY`
(AI sommelier) and the `S3_*` set (uploads). The server logs which optional
capabilities are off at boot, so read the first twenty lines of the log.

Two host properties are easy to miss and both have bitten this app: the
process must have a writable `/data` volume mounted (uploads are served from
`/data/uploads`), and business hours are computed for Asia/Bangkok — the host
clock being UTC is fine, the code carries the offset explicitly.

---

## Why the repository is big, and what to do about it

`.git` is ~568 MB while the entire tracked tree is ~79 MB. The difference is
rebuilt `dist/` bundles — a 4.4 MB `.wasm` committed on every frontend deploy.
This is a deliberate trade (Railway serves the prebuilt bundle instead of
running a wasm toolchain in Docker), and it costs a few MB of history per
deploy forever.

Shrinking it means either building the frontend inside the image and
un-tracking `dist/`, or rewriting history — both are architectural decisions
with a deploy-path blast radius, not cleanup. Until one of them is made, use
the shallow/local-only bundle above and the clone from GitHub; nobody needs to
carry 424 MB of old bundles to a new host.
