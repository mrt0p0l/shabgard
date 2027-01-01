import assert from 'node:assert/strict';
import fs from 'node:fs';
const workerSource = fs.readFileSync(new URL('../ui/relay/worker.js', import.meta.url), 'utf8');
const workerModule = await import(`data:text/javascript;base64,${Buffer.from(workerSource).toString('base64')}`);
const worker = workerModule.default;

const originalFetch = globalThis.fetch;
const authEnv = { RELAY_AUTH_KEY: 'test-secret-with-more-than-24-chars' };
const auth = { 'x-relay-auth': authEnv.RELAY_AUTH_KEY };
const makePost = (body, headers = {}) => new Request('https://shabgard-test.workers.dev/', {
  method: 'POST', headers: { 'content-type': 'application/json', ...headers }, body,
});

try {
  let response = await worker.fetch(new Request('https://shabgard-test.workers.dev/'), {});
  assert.equal(response.status, 200, 'health endpoint should respond');

  response = await worker.fetch(makePost('{"u":"https://example.com"}'), {});
  assert.equal(response.status, 503, 'unconfigured relay must fail closed');

  response = await worker.fetch(makePost('{"u":"https://example.com"}'), authEnv);
  assert.equal(response.status, 401, 'POST must require relay authentication');

  response = await worker.fetch(makePost('{bad-json', auth), authEnv);
  assert.equal(response.status, 400, 'malformed JSON should be a client error');

  // Validation must happen before optional upstream forwarding as well as direct fetch.
  let upstreamCalls = 0;
  globalThis.fetch = async () => {
    upstreamCalls += 1;
    return new Response(JSON.stringify({ s: 200, h: {}, b: '' }), { status: 200 });
  };
  const upstreamEnv = {
    ...authEnv,
    UPSTREAM_FORWARDER_URL: 'https://forwarder.example/relay',
    UPSTREAM_AUTH_KEY: 'upstream-test-key'
  };
  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/', m: { bad: true } }), auth), upstreamEnv);
  assert.equal(response.status, 400, 'invalid method must be rejected before upstream forwarding');
  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/', h: ['not', 'a', 'map'] }), auth), upstreamEnv);
  assert.equal(response.status, 400, 'invalid header container must be rejected before upstream forwarding');
  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/', ct: 'text/plain\r\nInjected: yes' }), auth), upstreamEnv);
  assert.equal(response.status, 400, 'invalid content type must be rejected before upstream forwarding');
  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/', h: { 'bad header': 'x' } }), auth), upstreamEnv);
  assert.equal(response.status, 400, 'invalid header names must be rejected before upstream forwarding');
  assert.equal(upstreamCalls, 0, 'malformed requests must never reach the upstream forwarder');

  let forwardedPayload;
  globalThis.fetch = async (_url, options) => {
    upstreamCalls += 1;
    forwardedPayload = JSON.parse(options.body);
    return new Response(JSON.stringify({ s: 200, h: {}, b: '' }), { status: 200 });
  };
  response = await worker.fetch(makePost(JSON.stringify({
    u: 'https://example.com/path', m: 'post',
    h: { authorization: 'Bearer target-token', host: 'attacker.invalid', 'x-relay-auth': 'leak' },
    b: btoa('body')
  }), auth), upstreamEnv);
  assert.equal(response.status, 200);
  assert.equal(forwardedPayload.u, 'https://example.com/path');
  assert.equal(forwardedPayload.m, 'POST', 'upstream receives a normalized method');
  assert.equal(forwardedPayload.f, 0, 'upstream must not recursively forward');
  assert.equal(forwardedPayload.h.authorization, 'Bearer target-token');
  assert.equal(forwardedPayload.h.host, undefined, 'hop-by-hop/host headers must not reach upstream');
  assert.equal(forwardedPayload.h['x-relay-auth'], undefined, 'relay authentication must not leak upstream');

  for (const url of [
    'http://127.0.0.1/', 'http://192.0.2.10/', 'http://[::1]/', 'http://[ff02::1]/',
    'http://[0:0:0:0:0:ffff:7f00:1]/', 'http://[2001:20::1]/',
    'http://[2001:2::1]/', 'http://[3fff::1]/', 'http://[64:ff9b::a9fe:a9fe]/',
    'http://[100::1]/', 'http://[2002::1]/'
  ]) {
    response = await worker.fetch(makePost(JSON.stringify({ u: url }), auth), authEnv);
    assert.equal(response.status, 400, `reserved target ${url} must be rejected`);
  }

  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/' + 'a'.repeat(2050) }), auth), authEnv);
  assert.equal(response.status, 414, 'overlong target URL should be rejected');

  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/', ct: 'text/plain\r\nX-Injected: yes' }), auth), authEnv);
  assert.equal(response.status, 400, 'content type must reject CR/LF injection');

  // Verify a content type supplied separately by the Apps Script payload reaches origin.
  let captured;
  globalThis.fetch = async (_url, options) => {
    captured = options;
    return new Response('ok', { status: 200 });
  };
  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/', m: 'POST', ct: 'application/json', b: btoa('{"ok":true}') }), auth), authEnv);
  assert.equal(response.status, 200);
  assert.equal(captured.headers.get('content-type'), 'application/json', 'ct must be forwarded as Content-Type');
  assert.equal(new TextDecoder().decode(captured.body), '{"ok":true}', 'base64 body must be forwarded intact');

  // Cross-origin redirect must not leak authorization or API-key headers.
  const redirectCalls = [];
  globalThis.fetch = async (url, options) => {
    redirectCalls.push({ url: String(url), headers: new Headers(options.headers) });
    if (redirectCalls.length === 1) return new Response(null, { status: 302, headers: { location: 'https://other.org/final' } });
    return new Response('ok', { status: 200 });
  };
  response = await worker.fetch(makePost(JSON.stringify({
    u: 'https://example.com/start', h: { authorization: 'Bearer secret', cookie: 'sid=secret', 'x-api-key': 'secret' }
  }), auth), authEnv);
  assert.equal(response.status, 200);
  assert.equal(redirectCalls.length, 2, 'redirect should be followed');
  for (const key of ['authorization', 'cookie', 'x-api-key']) {
    assert.equal(redirectCalls[1].headers.has(key), false, `${key} must not leak across redirect origins`);
  }

  // Redirects to local/reserved targets are rejected without fetching the second URL.
  globalThis.fetch = async () => new Response(null, { status: 302, headers: { location: 'http://127.0.0.1/admin' } });
  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/start' }), auth), authEnv);
  assert.equal(response.status, 502, 'redirect to loopback must be rejected');

  globalThis.fetch = async () => new Response(new Uint8Array(8 * 1024 * 1024 + 1), { status: 200 });
  response = await worker.fetch(makePost(JSON.stringify({ u: 'https://example.com/' }), auth), authEnv);
  assert.equal(response.status, 413, 'oversized upstream responses must be capped');

  console.log('Relay tests passed (health, fail-closed auth, unauthorized, malformed JSON, pre-forward validation and sanitized forwarding, reserved-address and URL validation, Content-Type/body forwarding, redirect credential stripping/blocking, response cap).');
} finally {
  globalThis.fetch = originalFetch;
}
