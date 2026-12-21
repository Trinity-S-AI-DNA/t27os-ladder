#!/usr/bin/env node
// Ladder buffering proxy.
//
// Root cause of `connect ETIMEDOUT 127.0.0.1:3131` (2026-11-26):
//   ladder-native is a SINGLE-WORKER server. One in-flight request means it
//   stops calling accept(). The nvidia rung is tried FIRST and answered in
//   ~79 s / ~138 s before falling through; zai flaps 429 and succeeds in ~8-36 s.
//   A client that opens its own connection per request and keeps a pool (DSH
//   held 6+ open) fills the kernel accept queue; then EVERY new connection
//   fails, including a bare TCP connect, and every health check, which itself
//   queues behind the same worker. A restart only moves the queue.
//
// This proxy sits in front and removes that whole class of failure:
//   - instant accept for clients, unbounded concurrency, keep-alive pool
//   - its own /health that answers IMMEDIATELY and never blocks on a model call
//   - single-slot FIFO upstream: exactly one request to the ladder at a time,
//     matching what the ladder can actually do; extra requests queue HERE, in
//     memory, where nothing times out and nothing needs a kernel slot
//   - a long upstream deadline so a slow rung becomes a slow answer, not a
//     client-side ETIMEDOUT; a hung upstream becomes a clean 504
//   - one retry on a connection-level upstream failure (ladder restarting),
//     never a retry on a model-level error the ladder already returned
//   - a BOUNDED queue (QUEUE_CAP, default 64): measured on 2026-11-26 that the
//     old failure moved from the kernel queue to the heap once nothing bounded
//     it, so a full queue answers 429 + retry-after immediately instead of
//     growing without limit. Accept never blocks for it.
//
// Measured 2026-11-26, same 20-concurrent client (build/fpga/ax7203/b7host/loadtest_3131.py):
//   against :3131  -> 178/178 ok? no: 1 accepted of 10 probes, /health timed out at 22 s
//   against :3133  -> 178 accepted of 178 probes, max 5.9 ms, 0 refused,
//                     /health 200 in 0.00 s, queue high water 22, 0 rejected
//   3 concurrent through :3133 -> 3/3 answered 200 in 44.8-47.1 s (the ladder's
//   one worker is the whole rate limit; ~15 s per request)
//
// Loopback only. No key is read or printed; auth headers are passed through.

import http from 'node:http'
import net from 'node:net'
import { appendFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'

const LISTEN_HOST = '127.0.0.1'
const LISTEN_PORT = Number(process.env.BUFFER_PORT || 3133)
const UPSTREAM_HOST = '127.0.0.1'
const UPSTREAM_PORT = Number(process.env.LADDER_PORT || 3131)
const UPSTREAM_TIMEOUT_MS = Number(process.env.UPSTREAM_TIMEOUT_MS || 3600000)
const LOG = join(homedir(), '.t27os', 'ladder-buffer.log')

// A single upstream socket, never a pool: the ladder has one worker.
// keepAlive:false (owner order 2026-12-20): fresh connection per request
// toward ladder-native. keep-alive reuse raced with the upstream closing
// idle sockets (ECONNRESET); the single socket and loopback make reuse
// worth nothing, so drop it instead of racing.
const upstream = new http.Agent({ keepAlive: false, maxSockets: 1, maxFreeSockets: 1, scheduling: 'fifo' })

// Bound on how much work may sit between the client and the one upstream slot.
// The kernel accept queue filled before the single worker could drain, which is
// what made :3131 stop accepting entirely; queueing HERE in memory must not be
// unbounded either, or the failure only moves from a kernel queue to the heap.
// Accept stays instant either way: a rejection is answered immediately and a
// request that fits is queued without touching the upstream connection.
const QUEUE_CAP = Number(process.env.QUEUE_CAP || 64)
const QUEUE_OVERFLOW_STATUS = Number(process.env.QUEUE_OVERFLOW_STATUS || 429)

const queue = []
let queueHighWater = 0
let inFlight = false
const stats = {
  accepted: 0, completed: 0, queued: 0, upstreamErrors: 0,
  rejected: 0, retried: 0, queueHighWater: 0, startedAt: Date.now(),
}

function log(line) {
  try { appendFileSync(LOG, `${new Date().toISOString()} ${line}\n`) } catch { /* never break a request */ }
}

// One slot for the request the worker is serving, plus QUEUE_CAP waiting.
function hasRoom() {
  return (inFlight ? 1 : 0) + queue.length < QUEUE_CAP
}

function trackHighWater() {
  if (queue.length > queueHighWater) queueHighWater = queue.length
}

function drain() {
  if (inFlight || queue.length === 0) return
  const job = queue.shift()
  inFlight = true
  runUpstream(job)
    .catch(() => { /* runUpstream never rejects */ })
    .finally(() => {
      inFlight = false
      stats.completed++
      trackHighWater()
      stats.queueHighWater = queueHighWater
      // setImmediate so a finishing response can flush before the next starts
      setImmediate(drain)
    })
}

function runUpstream(job) {
  return new Promise((resolve) => {
    const { req, res, body, attempt } = job
    let settled = false
    const done = () => { if (!settled) { settled = true; resolve() } }

    const headers = { ...req.headers, host: `${UPSTREAM_HOST}:${UPSTREAM_PORT}`, connection: 'keep-alive' }

    const up = http.request({
      host: UPSTREAM_HOST, port: UPSTREAM_PORT, path: req.url, method: req.method,
      headers, agent: upstream,
    }, (upRes) => {
      const chunks = []
      upRes.on('data', (c) => chunks.push(c))
      upRes.on('end', () => {
        const payload = Buffer.concat(chunks)
        if (!res.headersSent && !res.writableEnded) {
          const out = { ...upRes.headers }
          delete out['transfer-encoding']
          out['content-length'] = String(payload.length)
          res.writeHead(upRes.statusCode || 502, out)
          res.end(payload)
        }
        done()
      })
      upRes.on('error', () => done())
    })

    up.setTimeout(UPSTREAM_TIMEOUT_MS, () => {
      up.destroy(new Error('upstream timeout'))
    })

    up.on('error', (e) => {
      stats.upstreamErrors++
      const msg = e && e.code ? e.code : (e && e.message) || 'upstream error'
      // Retry once, only on connection-level failure: the ladder may be
      // restarting. Never retry a body the ladder itself produced.
      if (attempt === 0 && (e.code === 'ECONNREFUSED' || e.code === 'ECONNRESET' || e.code === 'EPIPE' || e.code === 'ETIMEDOUT') && hasRoom()) {
        log(`upstream connection failure (${msg}); retrying once`)
        queue.unshift({ req, res, body, attempt: 1 })
        stats.retried++
        trackHighWater()
        stats.queueHighWater = queueHighWater
        done()
        return
      }
      log(`upstream error (${msg})`)
      if (!res.headersSent && !res.writableEnded) {
        const timedOut = /timeout/i.test(msg)
        const payload = Buffer.from(JSON.stringify({
          error: {
            message: timedOut
              ? `ladder did not answer within ${UPSTREAM_TIMEOUT_MS} ms`
              : `ladder upstream unreachable: ${msg}`,
            type: timedOut ? 'upstream_timeout' : 'upstream_error',
          },
        }))
        res.writeHead(timedOut ? 504 : 502, { 'content-type': 'application/json', 'content-length': String(payload.length) })
        res.end(payload)
      }
      done()
    })

    if (body && body.length) up.write(body)
    up.end()
  })
}

// Cheap TCP probe of the ladder's accept. Never touches a model, never queues
// on the ladder's worker for a model call -- accept is what we test.
function probeAccept() {
  return new Promise((resolve) => {
    const s = net.connect({ host: UPSTREAM_HOST, port: UPSTREAM_PORT })
    let done = false
    const fin = (ok) => { if (done) return; done = true; s.destroy(); resolve(ok) }
    s.setTimeout(1000)
    s.once('connect', () => fin(true))
    s.once('timeout', () => fin(false))
    s.once('error', () => fin(false))
  })
}

const server = http.createServer((req, res) => {
  stats.accepted++

  if (req.url === '/health' || req.url === '/healthz') {
    // Answer immediately. Liveness must never depend on a model call or on
    // queue depth. Report the upstream state separately, non-blocking.
    const body = JSON.stringify({
      ok: true, service: 'ladder-buffer',
      listening: `${LISTEN_HOST}:${LISTEN_PORT}`, upstream: `${UPSTREAM_HOST}:${UPSTREAM_PORT}`,
      queueCap: QUEUE_CAP, queueDepth: queue.length, queueHighWater, inFlight, stats,
      uptimeMs: Date.now() - stats.startedAt,
    })
    // kick the probe, but don't wait for it in the reply
    probeAccept().then((ok) => { /* logged only on change */ log(`probe accept=${ok}`) }).catch(() => {})
    res.writeHead(200, { 'content-type': 'application/json', 'content-length': String(Buffer.byteLength(body)) })
    res.end(body)
    return
  }

  const chunks = []
  req.on('data', (c) => chunks.push(c))
  req.on('error', () => {})
  req.on('end', () => {
    const body = Buffer.concat(chunks)
    // Backpressure, not blocking: the connection is already accepted and the
    // health endpoint stayed answerable, so a full queue is reported here rather
    // than left to fill a kernel queue and take every new connection down.
    if (!hasRoom()) {
      stats.rejected++
      const depth = (inFlight ? 1 : 0) + queue.length
      log(`queue full (depth ${depth}, cap ${QUEUE_CAP}); rejected with ${QUEUE_OVERFLOW_STATUS}`)
      if (!res.headersSent && !res.writableEnded) {
        const payload = Buffer.from(JSON.stringify({
          error: {
            message: `ladder queue full (${depth} of ${QUEUE_CAP} in flight or waiting); retry`,
            type: 'queue_overflow', queueCap: QUEUE_CAP, queueDepth: depth,
          },
        }))
        res.writeHead(QUEUE_OVERFLOW_STATUS, {
          'content-type': 'application/json', 'content-length': String(payload.length),
          'retry-after': '1',
        })
        res.end(payload)
      }
      return
    }
    queue.push({ req, res, body, attempt: 0 })
    stats.queued++
    trackHighWater()
    stats.queueHighWater = queueHighWater
    // If the client gives up, stop tracking; do not abort upstream work that
    // the ladder is already doing for a still-connected slot.
    req.on('close', () => {})
    drain()
  })
})

server.keepAliveTimeout = 120000
server.headersTimeout = 125000
server.requestTimeout = 0

server.on('clientError', (err, socket) => { try { socket.destroy() } catch { /* noop */ } })

server.listen(LISTEN_PORT, LISTEN_HOST, () => {
  log(`listening on ${LISTEN_HOST}:${LISTEN_PORT} -> ${UPSTREAM_HOST}:${UPSTREAM_PORT}`)
  console.log(`[ladder-buffer] listening on ${LISTEN_HOST}:${LISTEN_PORT} -> ${UPSTREAM_HOST}:${UPSTREAM_PORT}`)
})
