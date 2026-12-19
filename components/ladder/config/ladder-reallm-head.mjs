#!/usr/bin/env node
// Ladder head rung: ordered provider chain in front of the T27 Ladder.
//
// Order (owner instruction): NVIDIA (build.nvidia.com) -> OpenCode Zen (local :3132)
// -> RealLM (reactotron). Only when all refuse does the untouched request fall
// back to ladder-buffer :3134 -> ladder-native :3131 (which itself walks
// nvidia -> zai -> openrouter -> ollama).
//
// Everything passes through this head on :3133, so OpenTrace on :4000 (set as
// REALLM_UPSTREAM or reached via the NVIDIA/Zen direct legs below) records
// every call with agent name from X-Trace-Agent.
//
// Loopback only. Keys live in the macOS Keychain (service ai.t27.os, accounts
// nvidia / reallm; env NVIDIA_KEY_ACCOUNT / REALLM_KEY_ACCOUNT override) and
// are never written to a file or logged. A small circuit breaker stops paying
// the RealLM timeout on every request after consecutive refusals.
import http from 'node:http'
import https from 'node:https'
import { execFileSync } from 'node:child_process'
import { appendFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'

const LISTEN_HOST = '127.0.0.1'
const LISTEN_PORT = Number(process.env.REALLM_HEAD_PORT || 3133)
const FALLBACK_HOST = '127.0.0.1'
const FALLBACK_PORT = Number(process.env.REALLM_FALLBACK_PORT || 3134)

// Provider chain
// All traffic goes through OpenTrace on :4000, which routes by path to the
// real upstreams (nvidia / zen / reallm). OpenTrace records every call.
const NVIDIA_URL = 'http://127.0.0.1:4000/v1/nvidia/chat/completions'
const ZEN_URL = 'http://127.0.0.1:4000/v1/zen/chat/completions'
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

const BREAKER_FAILS = Number(process.env.REALLM_BREAKER_FAILS || 2)
const BREAKER_COOLDOWN_MS = Number(process.env.REALLM_BREAKER_COOLDOWN_MS || 60000)
const FALLBACK_TIMEOUT_MS = Number(process.env.FALLBACK_TIMEOUT_MS || 3600000)
const LOG = join(homedir(), '.t27os', 'ladder-reallm.log')

const stats = {
  accepted: 0, nvidia200: 0, zen200: 0, reallm200: 0,
  refused: 0, fallbacks: 0, breakerSkips: 0, busySkips: 0, startedAt: Date.now(),
}
let inFlight = 0
let breakerFails = 0
let breakerOpenUntil = 0
const keyCache = { nvidia: { value: null, at: 0 }, reallm: { value: null, at: 0 } }

function log(line) {
  try { appendFileSync(LOG, `${new Date().toISOString()} ${line}\n`) } catch { /* never break a request */ }
}

function readKey(account) {
  const now = Date.now()
  const slot = keyCache[account]
  if (slot.value && now - slot.at < 60000) return slot.value
  try {
    const out = execFileSync('/usr/bin/security',
      ['find-generic-password', '-s', KEY_SERVICE, '-a', account, '-w'],
      { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] })
    const v = out.trim()
    slot.value = v || null
    slot.at = now
  } catch {
    slot.value = null
    slot.at = now
  }
  return slot.value
}

const fallbackAgent = new http.Agent({ keepAlive: true, maxSockets: 64, maxFreeSockets: 16 })

function forwardToFallback(req, res, body) {
  stats.fallbacks++
  const headers = { ...req.headers, host: `${FALLBACK_HOST}:${FALLBACK_PORT}` }
  if (body && body.length) headers['content-length'] = String(body.length)
  const up = http.request({
    host: FALLBACK_HOST, port: FALLBACK_PORT, path: req.url, method: req.method,
    headers, agent: fallbackAgent,
  }, (upRes) => {
    if (!res.headersSent) res.writeHead(upRes.statusCode || 502, upRes.headers)
    upRes.pipe(res)
    upRes.on('error', () => res.destroy())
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
  })
  res.on('close', () => { if (!res.writableEnded) up.destroy() })
  if (body && body.length) up.write(body)
  up.end()
}

// Try one provider. Resolves {ok:true, res} with an http.IncomingMessage to
// pipe, or {ok:false} on any failure (non-200, timeout, network error).
function tryProvider(name, url, headers, body, timeoutMs, rewriteModel, resWritable) {
  return new Promise((resolve) => {
    const isHttps = url.startsWith('https:')
    const mod = isHttps ? https : http
    const payload = rewriteModel ? Buffer.from(JSON.stringify(rewriteModel)) : body
    const up = mod.request(url, {
      method: 'POST',
      headers: {
        ...headers,
        'content-type': 'application/json',
        'content-length': String(payload.length),
        'accept-encoding': 'identity',
        // OpenTrace consumes this header (never forwarded upstream).
        'x-trace-agent': 'DSH',
      },
    }, (upRes) => {
      const status = upRes.statusCode || 0
      if (status !== 200) {
        upRes.resume()
        resolve({ ok: false, status, name })
        return
      }
      if (!resWritable) { upRes.destroy(); resolve({ ok: false, status: 0, name }); return }
      resolve({ ok: true, res: upRes, name })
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
    up.end(payload)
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

async function handleChat(req, res, rawBody) {
  let resWritable = true
  let parsed = null
  try { parsed = JSON.parse(rawBody.toString('utf8')) } catch { /* forward as-is down the chain */ }

  const wantsStream = parsed && !!parsed.stream
  const now = Date.now()
  if (now < breakerOpenUntil) {
    stats.breakerSkips++
    log(`breaker open (${Math.ceil((breakerOpenUntil - now) / 1000)}s left); fallback`)
    return forwardToFallback(req, res, rawBody)
  }
  if (inFlight >= CONCURRENCY) {
    stats.busySkips++
    log(`head busy (${inFlight}/${CONCURRENCY}); fallback`)
    return forwardToFallback(req, res, rawBody)
  }
  inFlight++
  const t0 = Date.now()

  const baseHeaders = { ...req.headers }
  delete baseHeaders['content-length']
  delete baseHeaders['host']

  const chain = [
    { name: 'nvidia', url: NVIDIA_URL, timeout: NVIDIA_HEADER_MS, rewrite: null, keyAccount: 'nvidia' },
    { name: 'zen', url: ZEN_URL, timeout: ZEN_HEADER_MS, rewrite: null, keyAccount: null },
    { name: 'reallm', url: REALLM_URL, timeout: wantsStream
        ? Math.min(STREAM_CAP_MS, Math.round(STREAM_BASE_MS + rawBody.length * STREAM_PER_BYTE_MS))
        : JSON_HEADER_MS,
      rewrite: parsed ? { ...parsed, model: REALLM_MODEL } : null, keyAccount: 'reallm' },
  ]

  let settled = false
  for (const step of chain) {
    if (settled) break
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
    const result = await tryProvider(step.name, step.url, baseHeaders, rawBody, step.timeout, step.rewrite, resWritable)
    if (result.ok) {
      settled = true
      inFlight--
      if (step.name === 'nvidia') stats.nvidia200++
      if (step.name === 'zen') stats.zen200++
      if (step.name === 'reallm') {
        stats.reallm200++
        breakerFails = 0
        breakerOpenUntil = 0
      }
      const ttfb = Date.now() - t0
      respond(res, result.res, resWritable)
      result.res.on('end', () => log(`head=${step.name} status=200 stream=${wantsStream} bytes=${rawBody.length} ttfb=${ttfb}ms total=${Date.now() - t0}ms`))
      result.res.on('error', () => { log(`head=${step.name} stream error after 200 bytes=${rawBody.length}`); res.destroy() })
      return
    }
    log(`head=${step.name} refused reason=${result.error || 'http_' + result.status} status=${result.status || 0} bytes=${rawBody.length} ${Date.now() - t0}ms; try next`)
  }

  // All providers refused -> fallback to ladder-buffer
  if (!settled) {
    stats.refused++
    breakerFails++
    if (breakerFails >= BREAKER_FAILS) {
      breakerOpenUntil = Date.now() + BREAKER_COOLDOWN_MS
      breakerFails = 0
      log(`breaker opened for ${BREAKER_COOLDOWN_MS}ms`)
    }
    inFlight--
    log(`head=all refused; fallback to buffer`)
    forwardToFallback(req, res, rawBody)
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
      breaker: { fails: breakerFails, openUntil: breakerOpenUntil || null, cooldownMs: BREAKER_COOLDOWN_MS },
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

server.listen(LISTEN_PORT, LISTEN_HOST, () => {
  log(`listening on ${LISTEN_HOST}:${LISTEN_PORT} -> nvidia -> zen -> reallm, fallback ${FALLBACK_HOST}:${FALLBACK_PORT}`)
  console.log(`[ladder-reallm] listening on ${LISTEN_HOST}:${LISTEN_PORT}, fallback ${FALLBACK_HOST}:${FALLBACK_PORT}`)
})
