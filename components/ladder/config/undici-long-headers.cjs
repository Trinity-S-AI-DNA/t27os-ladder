// Raise undici's headers/body timeouts for the DSH host process only.
//
// Why: Node's global fetch resolves undici's global dispatcher, whose stock
// headersTimeout is 300 s. DSH waits behind the T27 ladder's single upstream
// slot, so a queued model request can legitimately wait many minutes for
// response headers. Measured 2026-12-13: queueHighWater 19 on :3133 and a
// turn failed with UND_ERR_HEADERS_TIMEOUT after 5 retries.
//
// Loaded through NODE_OPTIONS=--require in ai.t27.dsh.plist, so it is inherited
// by every node child. The argv guard keeps the override inside the dsh CLI
// host: MCP servers and tool subprocesses keep undici's stock timeouts.
//
// 4_000_000 ms sits above DSH's own 1 h provider timeoutMs, so the SDK's
// AbortSignal fires first and the transport timeout never masks it.

const argv = process.argv.join(' ')
const isDshHost = argv.includes('@deepseek-ai/dsh/lib/bin.js') || argv.includes('/.bin/dsh ')
if (!isDshHost) return

const { Agent, setGlobalDispatcher } = require('/Users/playom/dsh023/node_modules/undici')

const TIMEOUT_MS = 4_000_000
// keepAliveTimeout 1500 ms (owner order 2026-12-20): the client must drop an
// idle connection BEFORE any server in the loopback chain closes it (head
// 3133 now holds 65 s, buffer 3134 120 s, stock Node server 5 s). Reusing a
// server-closed socket is the UND_ERR_SOCKET "other side closed" race.
setGlobalDispatcher(new Agent({
  headersTimeout: TIMEOUT_MS,
  bodyTimeout: TIMEOUT_MS,
  keepAliveTimeout: 1500,
  // keepAliveMaxTimeout 10 s убивал keep-alive-соединение посреди долгого
  // ответа zai (10-30 s): следующий запрос брал мёртвое соединение из пула
  // -> UND_ERR_SOCKET / ECONNREFUSED. 60 s покрывает любой ответ в цепочке.
  keepAliveMaxTimeout: 60000,
}))

try {
  const { appendFileSync } = require('node:fs')
  const { homedir } = require('node:os')
  appendFileSync(
    `${homedir()}/.t27os/undici-long-headers.log`,
    `${new Date().toISOString()} applied headersTimeout=${TIMEOUT_MS} argv1=${process.argv[1]}\n`,
  )
} catch { /* logging must never break startup */ }
