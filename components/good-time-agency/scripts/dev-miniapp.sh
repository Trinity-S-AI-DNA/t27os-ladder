#!/usr/bin/env bash
#
# Local Mini App stand — click through the real UI without Telegram.
#
# Why this exists: every UI check used to dead-end at "open the bot on your
# phone". The Mini App refuses to do anything without a signed
# `X-Telegram-Init-Data`, so a browser pointed at dist/ renders a shell and
# stops. Telegram itself does nothing magic here: `telegram-web-app.js` reads
# the initData out of the page's `#tgWebAppData=` fragment. Given a bot token
# we can sign that payload ourselves — so a stand running under a THROWAWAY
# token can hand out a valid session for any user id we like, including an
# admin one.
#
# That is not an auth bypass: the signature is real, and it verifies only
# against the throwaway token this stand boots with. Nothing here works against
# production, and no production credential is ever involved.
#
#     ./scripts/dev-miniapp.sh            # user session
#     ./scripts/dev-miniapp.sh --admin    # session whose id is in ADMIN_IDS
#
# Prints a URL. Open it in any browser and the app comes up authenticated.
set -euo pipefail
cd "$(dirname "$0")/.."

# A syntactically valid token that is not, and must never be, a real one. The
# whole stand is scoped to it: initData signed here is worthless anywhere else.
TEST_BOT_TOKEN="${TEST_BOT_TOKEN:-1234567890:AAFAKE-not-a-real-token-for-tests-only0}"
TEST_USER_ID="${TEST_USER_ID:-144022504}"
PORT="${DEV_MINIAPP_PORT:-8912}"
DB="${DEV_MINIAPP_DB:-postgresql://localhost/woody_selftest}"

case "${DB}" in
  *railway*|*rlwy.net*|*amazonaws*|*supabase*)
    echo "refusing to run against what looks like a hosted database: ${DB}" >&2
    exit 1;;
esac

bold() { printf '\033[1m%s\033[0m\n' "$1"; }

bold "▶ 1/3  build the server"
cargo build --quiet --features backend --bin good-time-agency-server 2>&1 | tail -5

bold "▶ 2/3  boot on :${PORT} against ${DB}"
BOT_TOKEN="${TEST_BOT_TOKEN}" \
DATABASE_URL="${DB}" \
ADMIN_IDS="${TEST_USER_ID}" \
ADMIN_PASSWORD="dev-stand-only" \
PORT="${PORT}" \
WEB_APP_URL="http://localhost:${PORT}" \
RUST_LOG="${RUST_LOG:-warn,woody_weed_bot=info}" \
  cargo run --quiet --features backend --bin good-time-agency-server >/tmp/dev-miniapp.log 2>&1 &
SERVER_PID=$!
trap 'kill ${SERVER_PID} 2>/dev/null || true' EXIT INT TERM

for _ in $(seq 1 60); do
  if curl -fsS "http://localhost:${PORT}/api/health" >/dev/null 2>&1; then break; fi
  if ! kill -0 "${SERVER_PID}" 2>/dev/null; then
    echo "  ✖ server died:"; tail -30 /tmp/dev-miniapp.log; exit 1
  fi
  sleep 1
done

bold "▶ 3/3  sign a session"
URL="$(TEST_BOT_TOKEN="${TEST_BOT_TOKEN}" TEST_USER_ID="${TEST_USER_ID}" PORT="${PORT}" \
  python3 scripts/sign_init_data.py)"

echo
bold "open this, the app comes up logged in:"
echo "  ${URL}"
echo
echo "admin screen:  ${URL/\#/admin#}"
echo "logs:          tail -f /tmp/dev-miniapp.log"
echo "Ctrl-C to stop."
wait "${SERVER_PID}"
