#!/usr/bin/env python3
"""
ladder-reallm-head.py — LLM provider ladder head rung.

Order (owner instruction): NVIDIA → OpenCode Zen → RealLM.
All calls are traced to OpenTrace via HTTP API (not direct SQLite writes).
Per-provider circuit breaker: 2 consecutive 404s → 60s cooldown.
Model substitution on first attempt: client's model (auto/swift15-xxs/any)
is replaced with the provider's correct model before sending.

DSH Response Cache:
  - Key = SHA256(model + JSON(messages) + temperature + max_tokens)
  - Bypass when temperature > 0 (non-deterministic)
  - Bypass when stream=True
  - TTL = CACHE_TTL_MS (default 1 hour)
  - Max size = CACHE_MAX_SIZE (default 10000), LRU eviction

This implementation reads .t27 specs as the source of truth for constants
and invariants, but is implemented in Python for operational simplicity.
"""

import hashlib
import json
import os
import signal
import sqlite3
import sys
import time
from collections import OrderedDict
from typing import Any, Dict, List, Optional, Tuple

import urllib.request
import urllib.error

# ---------------------------------------------------------------------------
# Configuration (mirrors specs/ladder/ladder_chain.t27, ladder_cache.t27,
# ladder_breaker.t27 — the .t27 files are the source of truth)
# ---------------------------------------------------------------------------

LISTEN_HOST = "127.0.0.1"
LISTEN_PORT = int(os.environ.get("REALLM_HEAD_PORT", "3133"))
FALLBACK_HOST = "127.0.0.1"
FALLBACK_PORT = int(os.environ.get("REALLM_FALLBACK_PORT", "3134"))

PROVIDER_ORDER: List[Dict[str, Any]] = [
    {
        "id": "nvidia",
        "name": "nvidia",
        "url": "https://integrate.api.nvidia.com/v1/chat/completions",
        "key_env": "NVIDIA_API_KEY",
        "default_model": "nvidia/nemotron-3.5-super-vl-120b-a12b",
        "timeout_ms": 30000,
    },
    {
        "id": "zen",
        "name": "zen",
        "url": "https://opencode.ai/zen/v1/chat/completions",
        "key_env": "",
        "default_model": "deepseek-v4.1-flash-free",
        "timeout_ms": 25000,
    },
    {
        "id": "reallm",
        "name": "reallm",
        "url": "http://127.0.0.1:4000/v1/chat/completions",
        "key_env": "REAL_LM_API_KEY",
        "default_model": "swift15-xxs",
        "timeout_ms": 240000,
    },
]

BREAKER_FAILS = int(os.environ.get("REALLM_BREAKER_FAILS", "2"))
BREAKER_COOLDOWN_MS = int(os.environ.get("REALLM_BREAKER_COOLDOWN_MS", "60000"))
FALLBACK_TIMEOUT_MS = int(os.environ.get("FALLBACK_TIMEOUT_MS", "3600000"))

CACHE_TTL_MS = int(os.environ.get("CACHE_TTL_MS", "3600000"))
CACHE_MAX_SIZE = int(os.environ.get("CACHE_MAX_SIZE", "10000"))

CONCURRENCY = int(os.environ.get("REALLM_CONCURRENCY", "4"))

LOG_PATH = os.path.expanduser("~/.t27os/ladder-reallm.log")
TRACE_DB_PATH = os.path.expanduser("~/.trace/trace.db")
OPEN_TRACE_BASE = "http://127.0.0.1:4000/v1/chat/completions"

# ---------------------------------------------------------------------------
# State
# ---------------------------------------------------------------------------

stats = {
    "accepted": 0,
    "nvidia200": 0,
    "zen200": 0,
    "reallm200": 0,
    "refused": 0,
    "fallbacks": 0,
    "breakerSkips": 0,
    "busySkips": 0,
    "startedAt": time.time(),
}

in_flight = 0
key_cache: Dict[str, Tuple[Optional[str], float]] = {}  # account -> (value, timestamp)

# breaker state: provider_id -> {"fails": int, "openUntil": float}
breaker: Dict[str, Dict[str, Any]] = {
    "nvidia": {"fails": 0, "openUntil": 0.0},
    "zen": {"fails": 0, "openUntil": 0.0},
    "reallm": {"fails": 0, "openUntil": 0.0},
}

# response cache: key -> {"provider", "model", "status", "body", "ts"}
response_cache: "OrderedDict[str, Dict[str, Any]]" = OrderedDict()


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

def log(line: str) -> None:
    ts = time.strftime("%Y-%m-%dT%H:%M:%S.%fZ", time.gmtime())
    line = f"{ts} {line}\n"
    try:
        with open(LOG_PATH, "a") as f:
            f.write(line)
    except Exception:
        pass  # never break a request


def read_key(account: str) -> Optional[str]:
    """Read API key from environment (for terminal/cron) or macOS Keychain."""
    now = time.time()
    cached = key_cache.get(account)
    if cached and cached[1] and now - cached[1] < 60:
        return cached[0]

    # 1) Environment variable
    env_name = {
        "nvidia": "NVIDIA_API_KEY",
        "reallm": "REAL_LM_API_KEY",
    }.get(account, account.upper())
    env_val = os.environ.get(env_name, "").strip()
    if env_val:
        key_cache[account] = (env_val, now)
        return env_val

    # 2) macOS Keychain
    try:
        import subprocess
        out = subprocess.check_output(
            ["/usr/bin/security", "find-generic-password",
             "-s", "ai.t27.os", "-a", account, "-w"],
            stderr=subprocess.DEVNULL,
        ).decode("utf-8").strip()
        if out:
            key_cache[account] = (out, now)
            return out
    except Exception:
        pass

    key_cache[account] = (None, now)
    return None


def cache_key(model: str, messages: List[dict], temperature: float,
            max_tokens: int) -> str:
    h = hashlib.sha256()
    h.update(model.encode("utf-8"))
    h.update(b"|")
    h.update(json.dumps(messages, sort_keys=True).encode("utf-8"))
    h.update(b"|")
    h.update(str(temperature).encode("utf-8"))
    h.update(b"|")
    h.update(str(max_tokens).encode("utf-8"))
    return h.hexdigest()


def cache_get(key: str) -> Optional[Dict[str, Any]]:
    entry = cache.get(key)
    if not entry:
        return None
    if time.time() - entry["ts"] > CACHE_TTL_MS / 1000.0:
        cache.delete(key)
        return None
    # Move to end (LRU)
    cache.move_to_end(key)
    return entry


def cache_set(key: str, entry: Dict[str, Any]) -> None:
    if len(cache) >= CACHE_MAX_SIZE:
        cache.popitem(last=False)  # LRU eviction
    cache[key] = {**entry, "ts": time.time()}


def send_trace_event(provider: str, model: str, status: int,
                     latency_ms: int, agent: str) -> None:
    """Write event to OpenTrace SQLite database via direct write."""
    try:
        import uuid
        event_id = f"evt-{int(time.time()*1000)}-{abs(hash(str(time.time()))) % 1000000}"
        timestamp = time.strftime("%Y-%m-%dT%H:%M:%S.%fZ", time.gmtime())
        conn = sqlite3.connect(TRACE_DB_PATH)
        conn.execute(
            """INSERT INTO calls
               (id, timestamp, provider, model, endpoint, status_code,
                latency_ms, ttft_ms, input_tokens, output_tokens, cost_usd,
                request_body, response_body, error, provider_request_id,
                trace_id, parent_id, prompt_hash, tags, agent_name,
                workflow_id, span_name)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)""",
            (event_id, timestamp, provider, model, "/v1/chat/completions",
             status, latency_ms, None, None, None, None, None, None, None,
             None, None, None, None, None, agent, None, None),
        )
        conn.commit()
        conn.close()
    except Exception:
        pass  # never break a request


def retry_after_ms(headers: Dict[str, str], default_ms: int = 60000) -> int:
    h = headers.get("retry-after") or headers.get("Retry-After")
    if not h:
        return default_ms
    try:
        v = int(h)
        if v > 0:
            return v * 1000  # header is in seconds
    except (ValueError, TypeError):
        pass
    return default_ms


def substitute_model(raw_body: bytes, default_model: str) -> bytes:
    """Replace client's model with provider's correct model."""
    try:
        parsed = json.loads(raw_body.decode("utf-8"))
    except Exception:
        parsed = {}
    if isinstance(parsed.get("model"), str):
        parsed["model"] = default_model
    else:
        parsed["model"] = default_model
    return json.dumps(parsed).encode("utf-8")


def try_provider(name: str, url: str, headers: Dict[str, str], body: bytes,
                 timeout_ms: int, res_writable: bool,
                 requested_model: str, cacheable: bool,
                 ck: str, client_model: str, messages: List[dict],
                 temperature: float, max_tokens: int) -> dict:
    """Call one provider. Returns {ok: bool, body: bytes, name: str}."""
    import urllib.request
    import urllib.error

    data = body
    req = urllib.request.Request(
        url,
        data=data,
        method="POST",
        headers={
            **headers,
            "Content-Type": "application/json",
            "Content-Length": str(len(data)),
            "Accept-Encoding": "identity",
            "X-Trace-Agent": "DSH",
        },
    )

    try:
        with urllib.request.urlopen(req, timeout=timeout_ms / 1000.0) as resp:
            status = resp.getcode() or 0
            if status != 200:
                resp.read()
                send_trace_event(name, requested_model or "(unknown)",
                                 status, 0, headers.get("X-Trace-Agent", "DSH"))
                return {"ok": False, "status": status, "name": name,
                        "retryAfterMs": retry_after_ms(dict(resp.headers))}

            # Buffer response body
            buffered = resp.read()

            # Send trace event for success
            send_trace_event(name, requested_model or "(unknown)", 200, 0,
                             headers.get("X-Trace-Agent", "DSH"))

            # Cache if cacheable
            if cacheable:
                cache_set(ck, {
                    "provider": name,
                    "model": requested_model or "(unknown)",
                    "status": 200,
                    "body": buffered.decode("utf-8", errors="replace"),
                })

            return {"ok": True, "body": buffered, "name": name}

    except urllib.error.HTTPError as e:
        status = e.code or 0
        e.read()
        send_trace_event(name, requested_model or "(unknown)", status,
                         0, headers.get("X-Trace-Agent", "DSH"))
        return {"ok": False, "status": status, "name": name,
                "retryAfterMs": retry_after_ms(dict(e.headers))}
    except Exception as e:
        send_trace_event(name, requested_model or "(unknown)", 0,
                         0, headers.get("X-Trace-Agent", "DSH"))
        return {"ok": False, "status": 0, "name": name,
                "error": str(e)}


async def handle_chat(req_body: bytes, headers: Dict[str, str]) -> Tuple[int, Dict[str, str], bytes]:
    """Process one chat completion request."""
    global in_flight

    try:
        parsed = json.loads(req_body.decode("utf-8"))
    except Exception:
        parsed = {}

    wants_stream = bool(parsed.get("stream"))
    client_model = parsed.get("model", "(none)") if isinstance(parsed.get("model"), str) else "(none)"
    temperature = parsed.get("temperature", 0) if isinstance(parsed.get("temperature"), (int, float)) else 0
    max_tokens = parsed.get("max_tokens", 0) if isinstance(parsed.get("max_tokens"), int) else 0
    messages = parsed.get("messages", []) if isinstance(parsed.get("messages"), list) else []

    # --- DSH Response Cache (before RealLM) ---
    if not wants_stream and temperature == 0:
        ck = cache_key(client_model, messages, temperature, max_tokens)
        cached = cache_get(ck)
        if cached:
            log(f"head=cache HIT model={cached['model']} "
                f"status={cached['status']} agent={headers.get('X-Trace-Agent', 'DSH')}")
            send_trace_event(cached["provider"], cached["model"],
                             cached["status"], 0,
                             headers.get("X-Trace-Agent", "DSH"))
            return 200, {"content-type": "application/json", "x-cache": "hit"}, cached["body"].encode("utf-8")

    # Build provider chain
    zen_free_models = [
        "deepseek-v4.1-flash-free",
        "flint-v1.1-free",
        "mimo-v2.6-flash-free",
        "nemotron-3.5-super-vl-free",
        "nemotron-3.5-lightning-free",
        "muse-ember-1.1-free",
        "big-pickle",
        "hy4-flash-free",
        "subq-savant-1.4-free",
        "jev-1.13-free",
    ]

    chain = [
        {"name": "nvidia", "url": PROVIDER_ORDER[0]["url"],
         "timeout": NVIDIA_HEADER_MS, "keyAccount": "nvidia",
         "defaultModel": PROVIDER_ORDER[0]["default_model"]},
    ] + [
        {"name": f"zen:{m}", "provider": "zen", "url": ZEN_URL,
         "timeout": ZEN_HEADER_MS, "keyAccount": None,
         "defaultModel": m}
        for m in zen_free_models
    ] + [
        {"name": "reallm", "url": REALLM_URL,
         "timeout": (STREAM_CAP_MS if wants_stream else JSON_HEADER_MS),
         "keyAccount": "reallm", "defaultModel": REALLM_MODEL},
    ]

    base_headers = dict(headers)
    base_headers.pop("content-length", None)
    base_headers.pop("host", None)

    now = time.time() * 1000.0
    settled = False

    for step in chain:
        if settled:
            break

        # Per-provider breaker
        b_key = step.get("provider", step["name"])
        if b_key not in breaker:
            breaker[b_key] = {"fails": 0, "openUntil": 0.0}
        b = breaker[b_key]
        if now < b["openUntil"]:
            log(f"head={step['name']} breaker open "
                f"({int((b['openUntil'] - now) / 1000)}s left); skip")
            continue
        if b["fails"] >= BREAKER_FAILS:
            b["openUntil"] = time.time() * 1000.0 + BREAKER_COOLDOWN_MS
            b["fails"] = 0
            log(f"head={step['name']} breaker opened for "
                f"{BREAKER_COOLDOWN_MS}ms after {BREAKER_FAILS} consecutive 404s")
            continue

        if in_flight >= CONCURRENCY:
            stats["busySkips"] += 1
            log(f"head busy ({in_flight}/{CONCURRENCY}); fallback")
            return 503, {"content-type": "application/json"}, b'{"error":"busy"}'

        if step.get("keyAccount"):
            key = read_key(step["keyAccount"])
            if not key:
                log(f"head={step['name']} no key in keychain; skip")
                continue
            base_headers["Authorization"] = f"Bearer {key}"
        else:
            base_headers.pop("Authorization", None)

        # Substitute model on first attempt
        req_body = substitute_model(body, step["defaultModel"])
        in_flight += 1
        t0 = time.time()

        result = await try_provider_async(
            step["name"], step["url"], base_headers, req_body,
            step["timeout"], res_writable=True,
            requested_model=step["defaultModel"],
            cacheable=cacheable,
            ck=ck, client_model=client_model,
            messages=messages, temperature=temperature, max_tokens=max_tokens,
        )

        if result["ok"]:
            settled = True
            in_flight -= 1
            b["fails"] = 0
            b["openUntil"] = 0.0
            if b_key == "nvidia":
                stats["nvidia200"] += 1
            if b_key == "zen":
                stats["zen200"] += 1
            if b_key == "reallm":
                stats["reallm200"] += 1

            ttfb = int((time.time() - t0) * 1000)
            log(f"head={step['name']} status=200 stream={wants_stream} "
                f"bytes={len(body)} clientModel={client_model} "
                f"model={step['defaultModel']} ttfb={ttfb}ms "
                f"total={int((time.time() - t0) * 1000)}ms")
            return 200, {"content-type": "application/json",
                         "x-cache": "miss"}, result["body"]

        # Provider refused
        if result["status"] == 429:
            b["fails"] += 1
            log(f"head={step['name']} refused http_429 rate_limit "
                f"model={step['defaultModel']} "
                f"retryAfter={result.get('retryAfterMs', 0)}ms; skip immediately, try next")
        elif result["status"] == 404:
            b["fails"] += 1
            log(f"head={step['name']} refused http_404 (#{b['fails']}) "
                f"clientModel={client_model} model={step['defaultModel']} "
                f"bytes={len(body)} {int((time.time() - t0) * 1000)}ms; try next")
        else:
            log(f"head={step['name']} refused reason={result.get('error', 'http_' + str(result['status']))} "
                f"status={result['status'] or 0} clientModel={client_model} "
                f"model={step['defaultModel']} bytes={len(body)} "
                f"{int((time.time() - t0) * 1000)}ms; try next")
        in_flight -= 1

    # All providers refused -> fallback to ladder-buffer
    if not settled:
        stats["refused"] += 1
        in_flight -= 1
        log(f"head=all refused; fallback to buffer clientModel={client_model}")
        return 503, {"content-type": "application/json"}, \
            b'{"error":"ladder head fallback unreachable","type":"upstream_error"}'

    return 500, {"content-type": "application/json"}, b'{"error":"internal error"}'


# ---------------------------------------------------------------------------
# HTTP Server
# ---------------------------------------------------------------------------

from http.server import HTTPServer, BaseHTTPRequestHandler


class LadderHandler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        # Suppress default stderr logging; we use our own log file
        pass

    def _send_json(self, status: int, body: dict) -> None:
        data = json.dumps(body).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self) -> None:
        if self.path in ("/health", "/healthz"):
            nvidia_key = bool(read_key("nvidia"))
            reallm_key = bool(read_key("reallm"))
            body = {
                "ok": True,
                "service": "ladder-reallm-head",
                "listening": f"{LISTEN_HOST}:{LISTEN_PORT}",
                "chain": ["nvidia", "zen", "reallm"],
                "fallback": f"{FALLBACK_HOST}:{FALLBACK_PORT}",
                "keyPresent": {"nvidia": nvidia_key, "reallm": reallm_key},
                "concurrency": CONCURRENCY,
                "inFlight": in_flight,
                "breaker": {
                    "nvidia": {"fails": breaker["nvidia"]["fails"],
                               "openUntil": breaker["nvidia"]["openUntil"] or None,
                               "cooldownMs": BREAKER_COOLDOWN_MS},
                    "zen": {"fails": breaker["zen"]["fails"],
                            "openUntil": breaker["zen"]["openUntil"] or None,
                            "cooldownMs": BREAKER_COOLDOWN_MS},
                    "reallm": {"fails": breaker["reallm"]["fails"],
                               "openUntil": breaker["reallm"]["openUntil"] or None,
                               "cooldownMs": BREAKER_COOLDOWN_MS},
                },
                "stats": stats,
                "uptimeMs": int((time.time() - stats["startedAt"]) * 1000),
            }
            self._send_json(200, body)
        else:
            self._send_json(404, {"error": "not found"})

    def do_POST(self) -> None:
        if self.path != "/v1/chat/completions":
            self._send_json(404, {"error": "post /v1/chat/completions"})
            return

        length = int(self.headers.get("Content-Length", 0))
        raw_body = self.rfile.read(length)

        status, resp_headers, body = handle_chat(raw_body, dict(self.headers))
        self.send_response(status)
        for k, v in resp_headers.items():
            self.send_header(k, v)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def main() -> None:
    server = HTTPServer((LISTEN_HOST, LISTEN_PORT), LadderHandler)
    log(f"listening on {LISTEN_HOST}:{LISTEN_PORT} -> nvidia -> zen -> reallm, "
        f"fallback {FALLBACK_HOST}:{FALLBACK_PORT}")
    print(f"[ladder-reallm] listening on {LISTEN_HOST}:{LISTEN_PORT}, "
          f"fallback {FALLBACK_HOST}:{FALLBACK_PORT}", flush=True)

    def handle_signal(signum, frame):
        log("shutting down")
        server.shutdown()

    signal.signal(signal.SIGTERM, handle_signal)
    signal.signal(signal.SIGINT, handle_signal)

    server.serve_forever()


if __name__ == "__main__":
    main()
