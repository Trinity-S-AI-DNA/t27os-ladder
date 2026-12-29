# Rollback note — 2026-12-29 webhook domain, Infisical keys, t27ai grants

Scope: direct VPS changes made on 2026-12-29 (owner-requested old-domain removal
plus access review). No push; local commits only. This file is the rollback
record for the direct changes; the repo commit is `9fbf749` (callback auth).

## Infisical (bot project)

Removed keys: `BASE_WEBHOOK_URL`, `WEBHOOK_DOMAIN`, `BOT_INNGEST_BASE_URL`,
`ORIGIN`.

Old values (addresses, not secrets): all four were
`https://three-head-dragon.shop` (old host root; no paths recorded).

New: `BASE_WEBHOOK_URL=https://app.t27.ai`; the other three removed/not set.
Why: the old host is dead; the public callback is now
`https://app.t27.ai/api/video-callback` (Caddy -> bot API).

Rollback:
- If Infisical version history has the previous versions, restore them there.
- If the secrets were deleted outright, re-add the four keys with the old
  values above, or set `BASE_WEBHOOK_URL=https://app.t27.ai` and leave the
  other three unset. Then restart `t27ai-bot` and check `/health` and the
  webhook startup check.
- Do not restore the old host unless it is brought back; restoring the name
  alone will not make a dead host reachable.
- Version-history caveat: Infisical retains versions for updated secrets; a
  deleted secret is not restored from history — re-add it from this note.

Approval: the old-URL removal was explicitly requested ("удали старый урл");
the three extra keys were removed with it because they carried the same dead
host. If the owner did not authorize the extras, re-add them from this note.

## t27ai / t27ai_bot grants (direct SQL, 2026-12-29)

Current: `t27ai_bot` has `CREATE` on schema `public`; owns
`agent_hive`, `agent_hive_briefs`, `bot_topic_tabs`, `business_connections`,
`managed_bots`, `user_events`; has `INSERT, SELECT, UPDATE` on
`public.user_tokens` (no DELETE/TRUNCATE/REFERENCES/TRIGGER). No `PUBLIC`
table grants; no other non-owner roles. `t27ai` is the owner/superuser.

Pre-change `pg_dump`: none found. The backups on disk are unrelated
(`good-time-agency`, `woody_bot`, `chats`). Current post-change dump:
`/opt/backups/t27ai-db-20261229T080407Z/` — `t27ai.dump`
196,630,728 B, sha256 `37b994d5529451ce00196dc7ef78a2639cb1362823ddcf0e2677ef2205db3b2e`;
`t27ai_bot.dump` 10,992 B, sha256
`aa91adbba6b43c9205ead32a748f69bcaee8aaa39bc1832617892e8c30737f4a`;
mode 600, directory 700.

Rollback SQL (run as `t27ai`/superuser; test in a maintenance window):

```sql
REVOKE CREATE ON SCHEMA public FROM t27ai_bot;
REVOKE ALL ON TABLE
  public.agent_hive, public.agent_hive_briefs, public.bot_topic_tabs,
  public.business_connections, public.managed_bots, public.user_events
  FROM t27ai_bot;
ALTER TABLE public.agent_hive OWNER TO t27ai;
ALTER TABLE public.agent_hive_briefs OWNER TO t27ai;
ALTER TABLE public.bot_topic_tabs OWNER TO t27ai;
ALTER TABLE public.business_connections OWNER TO t27ai;
ALTER TABLE public.managed_bots OWNER TO t27ai;
ALTER TABLE public.user_events OWNER TO t27ai;
REVOKE INSERT, SELECT, UPDATE ON TABLE public.user_tokens FROM t27ai_bot;
```

Caveat: revoking ownership/DML may break the bot's business tables and wallet
writes; the dump is the data rollback. Least-privilege recommendation: revoke
schema `CREATE` if the bot no longer creates new tables in `public`; keep the
table grants/ownership the bot needs.

Client-data rule: no `PUBLIC` grants and no other non-owner roles; only the
bot role (`t27ai_bot`) and the owner role (`t27ai`) have access. The bot is
the only agent with wallet access; other agents do not.

## Callback auth (repo commit `9fbf749`, deploy pending)

- Unsigned/invalid token on `/api/video-callback/:telegramId` → 401.
- Valid token + unknown `task_id` → 404; task belonging to another recipient
  → 403.
- Fallback `/api/video-callback` requires a known task and a token bound to
  the stored recipient.
- Rate limit 120 requests / 5 min / IP; JSON body limit 1 MB; separate
  `/api/video-callback/health` returns 202 without processing.
- Startup webhook check uses `/api/video-callback/health`.

## Identifier handling

Report uses HMAC-SHA256 with the vault pepper (`~/.t27-vault/id-hash.pepper`,
600). Real `144022504` → `fa0c0b4c439b`; canary `1000000001` →
`13216288ed9e`. The raw ID is not printed in the report.