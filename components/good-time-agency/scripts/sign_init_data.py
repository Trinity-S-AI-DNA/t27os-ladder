#!/usr/bin/env python3
"""Sign a Telegram Mini App initData payload with a throwaway bot token.

`telegram-web-app.js` builds `Telegram.WebApp.initData` from the page's
`#tgWebAppData=` fragment — it does not care who put it there. So a correctly
signed payload in the fragment is indistinguishable, to our own frontend, from
a session Telegram handed out. That is what makes the UI clickable outside
Telegram.

The signature is the same one `validate_init_data` checks:

    secret = HMAC-SHA256(key="WebAppData", msg=bot_token)
    hash   = HMAC-SHA256(key=secret, msg=data_check_string)

where data_check_string is every received field except `hash`, sorted by key,
joined with newlines. `signature` is NOT excluded — dropping it is the separate
third-party Ed25519 procedure, and confusing the two broke Mini App login for
everybody on 2026-09-19.

Only ever run this with a token that is not a real bot's. Prints a URL.
"""
import hashlib
import hmac
import json
import os
import time
import urllib.parse

TOKEN = os.environ.get("TEST_BOT_TOKEN", "1234567890:AAFAKE-not-a-real-token-for-tests-only0")
USER_ID = int(os.environ.get("TEST_USER_ID", "144022504"))
PORT = os.environ.get("PORT", "8899")
ORIGIN = os.environ.get("DEV_MINIAPP_ORIGIN", f"http://localhost:{PORT}")

if "AAFAKE" not in TOKEN and os.environ.get("I_KNOW_THIS_IS_NOT_A_REAL_TOKEN") != "1":
    raise SystemExit(
        "refusing to sign with what may be a real bot token: signing initData "
        "under a live token mints a session for any user id. Set "
        "I_KNOW_THIS_IS_NOT_A_REAL_TOKEN=1 only for a token you created to throw away."
    )

user = {
    "id": USER_ID,
    "first_name": "Dev",
    "last_name": "Stand",
    "username": "dev_stand",
    "language_code": "ru",
    "is_premium": False,
    "allows_write_to_pm": True,
}
fields = {
    "auth_date": str(int(time.time())),
    "query_id": "AADevStandLocalOnly",
    "user": json.dumps(user, separators=(",", ":"), ensure_ascii=False),
}

data_check_string = "\n".join(f"{k}={fields[k]}" for k in sorted(fields))
secret = hmac.new(b"WebAppData", TOKEN.encode(), hashlib.sha256).digest()
fields["hash"] = hmac.new(secret, data_check_string.encode(), hashlib.sha256).hexdigest()

init_data = urllib.parse.urlencode(fields)
fragment = urllib.parse.urlencode(
    {"tgWebAppData": init_data, "tgWebAppVersion": "7.0", "tgWebAppPlatform": "web"}
)
print(f"{ORIGIN}/#{fragment}")
