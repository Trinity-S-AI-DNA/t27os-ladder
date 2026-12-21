#!/usr/bin/env node
// Ladder head rung: ordered provider chain in front of the T27 Ladder.
//
// Order (owner instruction): NVIDIA (build.nvidia.com) -> OpenCode Zen (opencode.ai/zen/v1)
// -> RealLM (reactotron). Only when all refuse does the untouched request fall
// back to ladder-buffer :3134 -> ladder-native :3131.
//
// RealLM calls pass through OpenTrace on :4000 (traced). NVIDIA and Zen are
// called directly (OpenTrace npm binary cannot strip route prefixes, so
// routing through it doubles the path). All calls are logged here with
// provider name and X-Trace-Agent.
//
// Loopback only. Keys live in the macOS Keychain (service ai.t27.os, accounts
// nvidia / reallm; env NVIDIA_KEY_ACCOUNT / REALLM_KEY_ACCOUNT override) and
// are never written to a file or logged.
//
// Per-provider circuit breaker: after 2 consecutive 404s on a provider, that
// provider is disabled for 60 s. The reason is logged to the trace.
// Model substitution on first attempt: the client's model (auto / swift15-xxs
// / anything) is replaced with the provider's correct model before sending.

import crypto from 'node:crypto'
import http from 'node:http'
import https from 'node:https'
import { execFile, execFileSync } from 'node:child_process'
import fs, { appendFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'

const LISTEN_HOST = '127.0.0.1'
const LISTEN_PORT = Number(process.env.REALLM_HEAD_PORT || 3133)
const FALLBACK_HOST = '127.0.0.1'
const FALLBACK_PORT = Number(process.env.REALLM_FALLBACK_PORT || 3134)

// Provider chain. NVIDIA and Zen are called directly: the OpenTrace proxy
// routes /v1/nvidia and /v1/zen return 404 (measured 2026-12-20, config.toml
// route prefixes are not applied by the released binary). Visibility in the
// dashboard (:8080) comes from sendTraceEvent rows written by this head for
// every attempt and every fallback outcome, with the client's x-trace-agent.
// RealLM goes through the proxy :4000 (bare /v1 -> reallm.reactotron.ru) as
// before; if the proxy is down that rung is skipped and the chain falls
// through to the buffer (:3134 -> :3131).
const NVIDIA_URL = 'https://integrate.api.nvidia.com/v1/chat/completions'
const ZEN_URL = 'https://opencode.ai/zen/v1/chat/completions'
const REALLM_URL = 'http://127.0.0.1:4000/v1/chat/completions'
const REALLM_MODEL = 'swift15-xxs'
const KEY_SERVICE = 'ai.t27.os'
const KEY_ACCOUNT_NVIDIA = process.env.NVIDIA_KEY_ACCOUNT || 'nvidia'
const KEY_ACCOUNT_REALLM = process.env.REALLM_KEY_ACCOUNT || 'reallm'
const MAX_REQ_BYTES = 8 * 1024 * 1024
const CONCURRENCY = Number(process.env.REALLM_CONCURRENCY || 4)

// per-provider timeouts
const NVIDIA_HEADER_MS = Number(process.env.NVIDIA_HEADER_TIMEOUT_MS || 30000)
const ZEN_HEADER_MS = Number(process.env.ZEN_HEADER_TIMEOUT_MS || 25000)
const STREAM_BASE_MS = Number(process.env.REALLM_HEADER_BASE_MS || 15000)
const STREAM_PER_BYTE_MS = Number(process.env.REALLM_HEADER_PER_BYTE_MS || 0.35)
const STREAM_CAP_MS = Number(process.env.REALLM_HEADER_CAP_MS || 240000)
const JSON_HEADER_MS = Number(process.env.REALLM_JSON_TIMEOUT_MS || 240000)

// Per-provider circuit breaker: BREAKER_FAILS consecutive 404s disable the
// provider for BREAKER_COOLDOWN_MS.
const BREAKER_FAILS = Number(process.env.REALLM_BREAKER_FAILS || 2)
const BREAKER_COOLDOWN_MS = Number(process.env.REALLM_BREAKER_COOLDOWN_MS || 60000)
const FALLBACK_TIMEOUT_MS = Number(process.env.FALLBACK_TIMEOUT_MS || 3600000)
// Exponential backoff for 429 retries (matches opencode-free.patch.yml policy).
const RETRY_BASE_MS = Number(process.env.RETRY_BASE_MS || 2000)
const RETRY_CAP_MS = Number(process.env.RETRY_CAP_MS || 30000)
// Retry-After advertised on local 503 responses (seconds): a client that
// honours it backs off before retrying a saturated queue instead of burning
// its retries in a few seconds (owner 2026-12-20).
const RETRY_AFTER_503_SEC = Math.max(1, Math.round(Number(process.env.REALLM_503_RETRY_AFTER_SEC || 5)))
const LOG = join(homedir(), '.t27os', 'ladder-reallm.log')

// Response cache (DSH cache layer before RealLM).
// Key = SHA256(model + JSON.stringify(messages) + temperature + max_tokens).
// Do NOT cache when temperature > 0 (non-deterministic). TTL = CACHE_TTL_MS.
const CACHE_TTL_MS = Number(process.env.CACHE_TTL_MS || 3600000) // 1 hour
const cache = new Map() // key => { ts, provider, model, status, body }

function cacheKey(model, messages, temperature, maxTokens) {
  const h = crypto.createHash('sha256')
  h.update(model || '')
  h.update('|')
  h.update(JSON.stringify(messages || []))
  h.update('|')
  h.update(String(temperature ?? 0))
  h.update('|')
  h.update(String(maxTokens ?? 0))
  return h.digest('hex')
}

function cacheGet(key) {
  const entry = cache.get(key)
  if (!entry) return null
  if (Date.now() - entry.ts > CACHE_TTL_MS) {
    cache.delete(key)
    return null
  }
  return entry
}

function cacheSet(key, entry) {
  // Simple size cap to prevent unbounded growth
  if (cache.size > 10000) {
    const oldest = Math.min(...cache.values().map(e => e.ts))
    for (const [k, v] of cache) {
      if (v.ts === oldest) { cache.delete(k); break }
    }
  }
  cache.set(key, { ...entry, ts: Date.now() })
}

const stats = {
  accepted: 0, nvidia200: 0, zen200: 0, reallm200: 0,
  refused: 0, fallbacks: 0, breakerSkips: 0, busySkips: 0, startedAt: Date.now(),
}
let inFlight = 0
const keyCache = { nvidia: { value: null, at: 0 }, reallm: { value: null, at: 0 } }

// Per-provider breaker state: { fails, openUntil }
const breaker = {
  nvidia: { fails: 0, openUntil: 0 },
  zen: { fails: 0, openUntil: 0 },
  reallm: { fails: 0, openUntil: 0 },
}

function log(line) {
  try { appendFileSync(LOG, `${new Date().toISOString()} ${line}\n`) } catch { /* never break a request */ }
}

function readKey(account) {
  const now = Date.now()
  const slot = keyCache[account]
  if (slot.value && now - slot.at < 60000) return slot.value
  // 1) Environment variable (works when launched from terminal/cron)
  const envName = account === 'nvidia' ? 'NVIDIA_API_KEY' : account === 'reallm' ? 'REAL_LM_API_KEY' : account
  const envVal = process.env[envName]
  if (envVal && envVal.trim()) {
    slot.value = envVal.trim()
    slot.at = now
    return slot.value
  }
  // 2) macOS Keychain (works in user session and in gui/501 LaunchAgents)
  try {
    const out = execFileSync('/usr/bin/security',
      ['find-generic-password', '-s', KEY_SERVICE, '-a', account, '-w'],
      { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })
    const v = out.trim()
    slot.value = v || null
    slot.at = now
    return slot.value
  } catch (e) {
    // Log the real reason once per minute per account (never the value).
    const why = ((e && (e.message || String(e))) || 'unknown').split('\n').join(' | ')
    if (!slot.lastErrAt || now - slot.lastErrAt > 60000) {
      slot.lastErrAt = now
      log(`keychain read failed for account=${account}: ${why.slice(0, 200)}; trying key file`)
    }
  }
  // 3) Key file with mode 600 (file with key only, no .env)
  try {
    const keyFile = join(homedir(), '.t27os', 'keys', `${account}.key`)
    const v = fs.readFileSync(keyFile, 'utf8').trim()
    if (v) {
      slot.value = v
      slot.at = now
      return slot.value
    }
  } catch {
    // File not found or unreadable — key not available
  }
  slot.value = null
  slot.at = now
  return slot.value
}

// keepAlive:false on purpose: the buffer's server closed idle keep-alive
// sockets while this agent still reused them -> ECONNRESET storm (measured
// 10+ on 2026-12-19, ladder-reallm.log "fallback error ECONNRESET"). Fresh
// connection per fallback request; on localhost the cost is negligible.
const fallbackAgent = new http.Agent({ keepAlive: false, maxSockets: 64 })

// forwardToFallback — вызов ladder-buffer → ladder-native через отдельную очередь
async function forwardToFallback(req, res, body, clientModel) {
  stats.fallbacks++
  const headers = { ...req.headers, host: `${FALLBACK_HOST}:${FALLBACK_PORT}` }
  if (body && body.length) headers['content-length'] = String(body.length)

  const maxRetries = 3
  let attempt = 0

  // One immediate fresh-connection retry for keep-alive/socket races. Such a
  // retry is a transport event, never a provider refusal (breaker untouched).
  const isSocketErr = (m) => /ECONNRESET|EPIPE|EPROTO|UND_ERR_SOCKET|other side closed/i.test(String(m || ''))
  let socketRetried = false

  while (attempt < maxRetries) {
    attempt++
    const attemptStart = Date.now()

    // Acquire slot in ladder-native queue
    let slotAcquired = false
    try {
      await acquireLadderNativeSlot()
      slotAcquired = true
    } catch (e) {
      // queue_timeout or queue_overflow — cannot reach buffer either
      log(`head=fallback queue slot unavailable: ${(e && (e.code || e.message)) || e}; giving up`)
      if (!res.headersSent) {
        const payload = Buffer.from(JSON.stringify({
          error: { message: `ladder head queue unavailable`, type: 'queue_unavailable' },
        }))
        res.writeHead(503, { 'content-type': 'application/json', 'content-length': String(payload.length), 'retry-after': String(RETRY_AFTER_503_SEC) })
        res.end(payload)
      }
      return
    }
    try {
      const result = await new Promise((resolve, reject) => {
        const up = http.request({
          host: FALLBACK_HOST, port: FALLBACK_PORT, path: req.url, method: req.method,
          headers, agent: fallbackAgent,
        }, (upRes) => {
          const status = upRes.statusCode || 0
          if (!res.headersSent) res.writeHead(status || 502, upRes.headers)
          upRes.pipe(res)
          upRes.on('error', () => res.destroy())
          resolve({ status })
        })
        up.setTimeout(FALLBACK_TIMEOUT_MS, () => up.destroy(new Error('fallback timeout')))
        up.on('error', (e) => {
          const msg = (e && (e.code || e.message)) || 'unknown'
          log(`fallback error ${msg}`)
          if (!res.headersSent) {
            const payload = Buffer.from(JSON.stringify({
              error: { message: `ladder head fallback unreachable: ${msg}`, type: 'upstream_error' },
            }))
            res.writeHead(502, { 'content-type': 'application/json', 'content-length': String(payload.length) })
            res.end(payload)
          } else {
            res.destroy()
          }
          reject(e)
        })
        res.on('close', () => { if (!res.writableEnded) up.destroy() })
        if (body && body.length) up.write(body)
        up.end()
      })

      // Success
      if (result.status === 200) {
        log(`ladder-buffer OK on attempt ${attempt}/${maxRetries}`)
        sendTraceEvent('buffer', clientModel || '(unknown)', 200, Date.now() - attemptStart,
          req.headers['x-trace-agent'] || 'DSH')
        return
      }

      // 429 queue_overflow — retry with backoff
      if (result.status === 429 && attempt < maxRetries) {
        const backoffMs = Math.min(RETRY_BASE_MS * Math.pow(2, attempt - 1), RETRY_CAP_MS)
        log(`ladder-buffer 429 queue_overflow attempt ${attempt}/${maxRetries}, backoff ${backoffMs}ms`)
        sendTraceEvent('buffer', clientModel || '(unknown)', 429, Date.now() - attemptStart,
          req.headers['x-trace-agent'] || 'DSH')
        await new Promise(resolve => setTimeout(resolve, backoffMs))
        continue
      }

      // Other error — stop retrying
      log(`ladder-buffer status ${result.status} on attempt ${attempt}/${maxRetries}, giving up`)
      sendTraceEvent('buffer', clientModel || '(unknown)', result.status, Date.now() - attemptStart,
        req.headers['x-trace-agent'] || 'DSH')
      return
    } catch (e) {
      // Before 2026-12-20 this catch did not exist (try/finally only): the
      // rejection escaped as an unhandled rejection and KILLED this process,
      // so clients saw the socket close mid-request ("other side closed").
      // Handle it: one immediate fresh-connection retry for transport races,
      // never counted as a provider refusal; otherwise the 502 the error
      // handler already wrote stands.
      const msg = (e && (e.code || e.message)) || 'unknown'
      if (isSocketErr(msg) && !socketRetried) {
        socketRetried = true
        attempt-- // transport event, not a retry slot
        log(`fallback socket error ${msg}; one immediate retry on a fresh connection (not a refusal)`)
        continue
      }
      return
    } finally {
      if (slotAcquired) releaseLadderNativeSlot()
    }
  }

  // All retries exhausted
  if (!res.headersSent) {
    const payload = Buffer.from(JSON.stringify({
      error: { message: `ladder head fallback queue overflow after ${maxRetries} retries`, type: 'queue_overflow' },
    }))
    res.writeHead(503, { 'content-type': 'application/json', 'content-length': String(payload.length), 'retry-after': String(RETRY_AFTER_503_SEC) })
    res.end(payload)
  }
}

// Write an event directly to the OpenTrace SQLite database (~/.trace/trace.db).
// Fields: provider, model, status, latency_ms, agent_name.
// Fire-and-forget: never blocks or breaks the caller.
function sendTraceEvent(provider, model, status, latencyMs, agent) {
  try {
    const id = 'evt-' + Date.now() + '-' + Math.floor(Math.random() * 1000000)
    const timestamp = new Date().toISOString()
    const endpoint = '/v1/chat/completions'
    const p = String(provider == null ? '' : provider).replace(/'/g, "''")
    const m = String(model == null ? '' : model).replace(/'/g, "''")
    const a = String(agent == null ? 'DSH' : agent).replace(/'/g, "''")
    const sql = `INSERT INTO calls (id, timestamp, provider, model, endpoint, status_code, latency_ms, ttft_ms, input_tokens, output_tokens, cost_usd, request_body, response_body, error, provider_request_id, trace_id, parent_id, prompt_hash, tags, agent_name, workflow_id, span_name) VALUES ('${id}', '${timestamp}', '${p}', '${m}', '${endpoint}', ${status}, ${latencyMs}, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, '${a}', NULL, NULL);`
    const dbPath = '/Users/playom/.trace/trace.db'
    execFile('/usr/bin/sqlite3', [dbPath, sql], (err) => {
      if (err) { /* never break a request */ }
    })
  } catch { /* never break a request */ }
}

// Parse Retry-After header value into milliseconds.
// Default 60 s when header missing or unparseable.
function retryAfterMs(headers, defaultMs = 60000) {
  const h = headers && (headers['retry-after'] || headers['Retry-After'])
  if (!h) return defaultMs
  const v = Number(h)
  if (Number.isFinite(v) && v > 0) {
    // Header may be seconds (typical) — treat as seconds
    return v * 1000
  }
  return defaultMs
}

// Try one provider. The model is ALREADY substituted to the provider's correct
// model by the caller before this is called. `requestedModel` is the original
// model the client asked for (used only for the trace event). Resolves
// {ok:true, body, name} or {ok:false, status, name, error, retryAfterMs}.
// When cacheable is true, the response body is buffered and cached.
function tryProvider(name, url, headers, body, timeoutMs, resWritable, requestedModel, cacheable, ck, clientModel, messages, temperature, maxTokens) {
  return new Promise((resolve) => {
    const isHttps = url.startsWith('https:')
    const mod = isHttps ? https : http
    const up = mod.request(url, {
      method: 'POST',
      headers: {
        ...headers,
        'content-type': 'application/json',
        'content-length': String(body.length),
        'accept-encoding': 'identity',
        // OpenTrace consumes this header (never forwarded upstream). Keep the
        // client's agent name when it sends one (e.g. opencode), else DSH.
        ...(headers['x-trace-agent'] ? {} : { 'x-trace-agent': 'DSH' }),
      },
    }, (upRes) => {
      const status = upRes.statusCode || 0
      const raMs = retryAfterMs(upRes.headers)
      if (status !== 200) {
        upRes.resume()
        // Send trace event for the refusal (provider, model used for this attempt, status)
        sendTraceEvent(name, requestedModel || '(unknown)', status, raMs, headers['x-trace-agent'] || 'DSH')
        resolve({ ok: false, status, name, retryAfterMs: raMs })
        return
      }
      if (!resWritable) { upRes.destroy(); resolve({ ok: false, status: 0, name }); return }
      // Buffer response body for potential caching
      const chunks = []
      upRes.on('data', (c) => chunks.push(c))
      upRes.on('end', () => {
        const buffered = Buffer.concat(chunks)
        // Send trace event for the success
        sendTraceEvent(name, requestedModel || '(unknown)', 200, 0, headers['x-trace-agent'] || 'DSH')
        // Cache if cacheable (cacheable already implies non-streaming, temperature=0)
        if (cacheable) {
          cacheSet(ck, {
            provider: name,
            model: requestedModel || '(unknown)',
            status: 200,
            body: buffered.toString('utf8'),
          })
        }
        resolve({ ok: true, body: buffered, name })
      })
      upRes.on('error', () => { /* upstream stream error; client response handled in handleChat */ })
    })
    let settled = false
    up.on('error', (e) => {
      if (settled) return
      settled = true
      resolve({ ok: false, status: 0, name, error: (e && (e.code || e.message)) || 'unknown' })
    })
    const timer = setTimeout(() => {
      if (settled) return
      settled = true
      up.destroy(new Error('header_timeout'))
      resolve({ ok: false, status: 0, name, error: 'header_timeout' })
    }, timeoutMs)
    up.on('close', () => { if (!settled) { settled = true; clearTimeout(timer) } })
    up.end(body)
  })
}

function respond(res, upRes, resWritable) {
  if (!resWritable) return
  const out = { ...upRes.headers }
  delete out['transfer-encoding']
  delete out['connection']
  delete out['content-length']
  delete out['keep-alive']
  res.writeHead(200, out)
  upRes.pipe(res)
  upRes.on('error', () => res.destroy())
}

// Substitute the client's model with the provider's correct model before
// sending. Returns the rewritten body Buffer.
function substituteModel(rawBody, defaultModel) {
  let parsed
  try { parsed = JSON.parse(rawBody.toString('utf8')) } catch { parsed = {} }
  if (typeof parsed.model === 'string') {
    parsed.model = defaultModel
  } else {
    parsed.model = defaultModel
  }
  return Buffer.from(JSON.stringify(parsed))
}

// LADDER-NATIVE QUEUE (separate from ladder-reallm concurrency)
// ladder-native on :3131 has its own 64-slot queue. We add our own queue
// in front so we don't flood it when all 64 slots are busy.
// MAX_LADDER_NATIVE_CONCURRENCY = 4 simultaneous calls to ladder-native
// MAX_LADDER_NATIVE_QUEUE = 64 waiting requests
// QUEUE_TIMEOUT_MS = 60 seconds max wait in queue
const LADDER_NATIVE_CONCURRENCY = 4
const LADDER_NATIVE_QUEUE_MAX = 64
const LADDER_NATIVE_QUEUE_TIMEOUT_MS = 60000

let ladderNativeInFlight = 0
let ladderNativeQueue = [] // array of { resolve, reject, startTime }
let ladderNativeQueueTimer = null

function processLadderNativeQueue() {
  while (ladderNativeInFlight < LADDER_NATIVE_CONCURRENCY && ladderNativeQueue.length > 0) {
    const entry = ladderNativeQueue.shift()
    // Check if this request has been waiting too long
    const waitTime = Date.now() - entry.startTime
    if (waitTime > LADDER_NATIVE_QUEUE_TIMEOUT_MS) {
      entry.reject(new Error('queue_timeout'))
      continue
    }
    ladderNativeInFlight++
    entry.resolve()
  }
  if (ladderNativeQueue.length > 0 && !ladderNativeQueueTimer) {
    ladderNativeQueueTimer = setTimeout(() => {
      ladderNativeQueueTimer = null
      processLadderNativeQueue()
    }, 500)
  }
}

function acquireLadderNativeSlot() {
  return new Promise((resolve, reject) => {
    if (ladderNativeInFlight < LADDER_NATIVE_CONCURRENCY) {
      ladderNativeInFlight++
      resolve()
    } else if (ladderNativeQueue.length >= LADDER_NATIVE_QUEUE_MAX) {
      reject(new Error('queue_overflow'))
    } else {
      ladderNativeQueue.push({
        // processLadderNativeQueue() already increments ladderNativeInFlight
        // when it grants the slot; incrementing here too leaked one slot per
        // queued request and wedged the queue at the cap (503 on 2026-12-20).
        resolve,
        reject,
        startTime: Date.now(),
      })
      if (!ladderNativeQueueTimer) {
        ladderNativeQueueTimer = setTimeout(() => {
          ladderNativeQueueTimer = null
          processLadderNativeQueue()
        }, 500)
      }
    }
  })
}

function releaseLadderNativeSlot() {
  ladderNativeInFlight = Math.max(0, ladderNativeInFlight - 1)
  processLadderNativeQueue()
}

async function handleChat(req, res, rawBody) {
  let resWritable = true
  const now = Date.now()
  let parsed = null
  try { parsed = JSON.parse(rawBody.toString('utf8')); } catch { /* forward as-is down the chain */ }
  const wantsStream = parsed && !!parsed.stream

  const clientModel = parsed && typeof parsed.model === 'string' ? parsed.model : '(none)'
  const temperature = parsed && typeof parsed.temperature === 'number' ? parsed.temperature : 0
  const maxTokens = parsed && typeof parsed.max_tokens === 'number' ? parsed.max_tokens : 0
  const messages = parsed && Array.isArray(parsed.messages) ? parsed.messages : []

  // === DSH RESPONSE CACHE (before RealLM) ===
  // Skip cache for streaming or non-deterministic (temperature > 0) requests
  let cached = null
  if (!wantsStream && temperature === 0) {
    const ck = cacheKey(clientModel, messages, temperature, maxTokens)
    cached = cacheGet(ck)
    if (cached) {
      log(`head=cache HIT model=${cached.model} status=${cached.status} agent=${req.headers['x-trace-agent'] || 'DSH'}`)
      // Write trace event for cache hit
      sendTraceEvent(cached.provider, cached.model, cached.status, 0, req.headers['x-trace-agent'] || 'DSH')
      resWritable = true
      res.writeHead(200, { 'content-type': 'application/json', 'x-cache': 'hit' })
      res.end(cached.body)
      return
    }
  }
  const ZEN_FREE_MODELS = [
    'deepseek-v4.1-flash-free',
    'flint-v1.1-free',
    'mimo-v2.6-flash-free',
    'nemotron-3.5-super-vl-free',
    'nemotron-3.5-lightning-free',
    'muse-ember-1.1-free',
    'big-pickle',
    'hy4-flash-free',
    'subq-savant-1.4-free',
    'jev-1.13-free',
  ]

  // Build the chain: NVIDIA first, then every Zen free model as its own attempt, then paid RealLM
  const chain = [
    { name: 'nvidia', url: NVIDIA_URL, timeout: NVIDIA_HEADER_MS, keyAccount: 'nvidia', defaultModel: 'nvidia/nemotron-3.5-super-vl-120b-a12b' },
    ...ZEN_FREE_MODELS.map(m => ({
      name: `zen:${m}`,
      provider: 'zen',
      url: ZEN_URL,
      timeout: ZEN_HEADER_MS,
      keyAccount: null,
      defaultModel: m,
    })),
    { name: 'reallm', url: REALLM_URL, timeout: wantsStream
        ? Math.min(STREAM_CAP_MS, Math.round(STREAM_BASE_MS + rawBody.length * STREAM_PER_BYTE_MS))
        : JSON_HEADER_MS, keyAccount: 'reallm', defaultModel: REALLM_MODEL },
  ]

  const baseHeaders = { ...req.headers }
  delete baseHeaders['content-length']
  delete baseHeaders['host']

  let settled = false
  for (const step of chain) {
    if (settled) break

    // Per-provider breaker: skip if this provider is cooling down
    const bKey = step.provider || step.name
    if (!breaker[bKey]) breaker[bKey] = { fails: 0, openUntil: 0 }
    const b = breaker[bKey]
    if (now < b.openUntil) {
      log(`head=${step.name} breaker open (${Math.ceil((b.openUntil - now) / 1000)}s left); skip`)
      continue
    }
    if (b.fails >= BREAKER_FAILS) {
      b.openUntil = Date.now() + BREAKER_COOLDOWN_MS
      b.fails = 0
      log(`head=${step.name} breaker opened for ${BREAKER_COOLDOWN_MS}ms after ${BREAKER_FAILS} consecutive 404s`)
      continue
    }

    if (inFlight >= CONCURRENCY) {
      stats.busySkips++
      log(`head busy (${inFlight}/${CONCURRENCY}); fallback`)
      // No inFlight-- here: this request never took a slot.
      return forwardToFallback(req, res, rawBody, clientModel)
    }

    if (step.keyAccount) {
      const key = readKey(step.keyAccount)
      if (!key) {
        log(`head=${step.name} no key in keychain; skip`)
        continue
      }
      baseHeaders.authorization = `Bearer ${key}`
    } else {
      delete baseHeaders.authorization
    }

    // Substitute model on the first attempt — never send client's model to NVIDIA/Zen
    const body = substituteModel(rawBody, step.defaultModel)
    inFlight++
    const t0 = Date.now()

    const cacheable = !wantsStream && temperature === 0
    const ck = cacheKey(clientModel, messages, temperature, maxTokens)

    // Wrap tryProvider with ladder-native queue for ladder-native calls (fallback)
    const tryProviderWithQueue = async (stepResult) => {
      if (step.name === 'reallm') {
        // Ladder-native calls go through queue
        let slotAcquired = false
        try {
          await acquireLadderNativeSlot()
          slotAcquired = true
        } catch (e) {
          // queue_timeout or queue_overflow — treat as provider refusal
          log(`head=reallm queue slot unavailable: ${(e && (e.code || e.message)) || e}; treating as refusal`)
          return { ok: false, status: 0, name: 'reallm', error: String(e && (e.code || e.message)) || 'queue_unavailable' }
        }
        try {
          const result = await tryProvider(step.name, step.url, baseHeaders, body, step.timeout, resWritable, step.defaultModel, cacheable, ck, clientModel, messages, temperature, maxTokens)
          return result
        } finally {
          if (slotAcquired) releaseLadderNativeSlot()
        }
      } else {
        return await tryProvider(step.name, step.url, baseHeaders, body, step.timeout, resWritable, step.defaultModel, cacheable, ck, clientModel, messages, temperature, maxTokens)
      }
    }

    let result = await tryProviderWithQueue()
    // One immediate fresh-connection retry when the socket died in transit
    // (keep-alive race): a transport event, never a provider refusal — the
    // breaker only counts 404s, and status-0 errors never increment it.
    if (!result.ok && !result.status &&
        /ECONNRESET|EPIPE|EPROTO|UND_ERR_SOCKET|other side closed/i.test(String(result.error || ''))) {
      log(`head socket error ${result.error} on ${result.name}; one immediate retry on a fresh connection (not a refusal)`)
      result = await tryProviderWithQueue()
    }

    if (result.ok) {
      settled = true
      inFlight = Math.max(0, inFlight - 1)
      b.fails = 0
      b.openUntil = 0
      if (bKey === 'nvidia') stats.nvidia200++
      if (bKey === 'zen') stats.zen200++
      if (bKey === 'reallm') {
        stats.reallm200++
      }
      const ttfb = Date.now() - t0
      // Write buffered body to client
      resWritable = true
      res.writeHead(200, { 'content-type': 'application/json', 'x-cache': cached ? 'hit' : 'miss' })
      res.end(result.body)
      return
    }

    // Provider refused.
    if (result.status === 429) {
      b.fails++
      // Immediate failover to next provider — no waiting on a rate-limited model.
      // Circuit breaker (b.fails >= BREAKER_FAILS) still opens cooldown after
      // consecutive failures, so a persistently rate-limited model is taken off
      // the route for BREAKER_COOLDOWN_MS.
      log(`head=${step.name} refused http_429 rate_limit model=${step.defaultModel} retryAfter=${result.retryAfterMs}ms; immediate next provider (no wait)`)
    } else if (result.status === 404) {
      b.fails++
      log(`head=${step.name} refused http_404 (#${b.fails}) clientModel=${clientModel} model=${step.defaultModel} bytes=${rawBody.length} ${Date.now() - t0}ms; try next`)
    } else {
      log(`head=${step.name} refused reason=${result.error || 'http_' + result.status} status=${result.status || 0} clientModel=${clientModel} model=${step.defaultModel} bytes=${rawBody.length} ${Date.now() - t0}ms; try next`)
    }
    inFlight = Math.max(0, inFlight - 1)
  }

  // All providers refused -> fallback to ladder-buffer
  if (!settled) {
    stats.refused++
    // No inFlight-- here: every attempt already released its slot above.
    log(`head=all refused; fallback to buffer clientModel=${clientModel}`)
    forwardToFallback(req, res, rawBody, clientModel)
  }
}

const server = http.createServer((req, res) => {
  stats.accepted++
  const url = req.url || '/'

  if (url === '/health' || url === '/healthz') {
    const nvidiaKey = !!readKey('nvidia')
    const reallmKey = !!readKey('reallm')
    const body = JSON.stringify({
      ok: true, service: 'ladder-reallm-head',
      listening: `${LISTEN_HOST}:${LISTEN_PORT}`,
      chain: ['nvidia', 'zen', 'reallm'],
      fallback: `${FALLBACK_HOST}:${FALLBACK_PORT}`,
      keyPresent: { nvidia: nvidiaKey, reallm: reallmKey },
      concurrency: CONCURRENCY, inFlight,
      breaker: {
        nvidia: { fails: breaker.nvidia.fails, openUntil: breaker.nvidia.openUntil || null },
        zen: { fails: breaker.zen.fails, openUntil: breaker.zen.openUntil || null },
        reallm: { fails: breaker.reallm.fails, openUntil: breaker.reallm.openUntil || null },
      },
      cooldownMs: BREAKER_COOLDOWN_MS,
      stats, uptimeMs: Date.now() - stats.startedAt,
    })
    res.writeHead(200, { 'content-type': 'application/json', 'content-length': String(Buffer.byteLength(body)) })
    res.end(body)
    return
  }

  const chunks = []
  let size = 0
  let tooBig = false
  req.on('data', (c) => {
    if (tooBig) return
    size += c.length
    if (size > MAX_REQ_BYTES) { tooBig = true; chunks.length = 0; return }
    chunks.push(c)
  })
  req.on('error', () => {})
  req.on('end', () => {
    if (tooBig) {
      const payload = Buffer.from(JSON.stringify({ error: { message: `request body over ${MAX_REQ_BYTES} bytes`, type: 'request_too_large' } }))
      res.writeHead(413, { 'content-type': 'application/json', 'content-length': String(payload.length) })
      res.end(payload)
      return
    }
    const body = Buffer.concat(chunks)
    if (req.method === 'POST' && url.split('?')[0] === '/v1/chat/completions') {
      handleChat(req, res, body)
    } else {
      forwardToFallback(req, res, body)
    }
  })
})

// Server side of the keep-alive bargain: hold idle sockets longer than any
// client (undici default 4 s, DSH dispatcher 1.5 s) so the CLIENT always
// closes first and never writes into a server-closed socket.
server.keepAliveTimeout = 65000
server.headersTimeout = 66000

server.listen(LISTEN_PORT, LISTEN_HOST, () => {
  log(`listening on ${LISTEN_HOST}:${LISTEN_PORT} -> nvidia -> zen -> reallm, fallback ${FALLBACK_HOST}:${FALLBACK_PORT}`)
  console.log(`[ladder-reallm] listening on ${LISTEN_HOST}:${LISTEN_PORT}, fallback ${FALLBACK_HOST}:${FALLBACK_PORT}`)
})
