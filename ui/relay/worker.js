// Cloudflare Worker

// Set these as Cloudflare Worker variables/secrets; never commit live credentials.
const DEFAULT_WORKER_URL = "myworker.workers.dev";
// The wizard fills this per deployment. Prefer a Cloudflare secret in env.RELAY_AUTH_KEY.
const CONFIGURED_RELAY_AUTH_KEY = "STRONG_SECRET_KEY";
const MAX_REQUEST_BYTES = 2 * 1024 * 1024;
const MAX_RESPONSE_BYTES = 8 * 1024 * 1024;

const DEFAULT_UPSTREAM_TIMEOUT_MS = 25000;

export default {
    async fetch(request, env) {
        try {
            const hop = request.headers.get("x-relay-hop");
            const fwdHop = request.headers.get("x-fwd-hop");
            if (hop === "1" || fwdHop === "1") {
                return json({ e: "loop detected" }, 508);
            }

            if (request.method === "GET") {
                return json({ e: "Relay is Active." }, 200);
            }

            if (request.method !== "POST") {
                return json({ e: "Method not allowed." }, 405);
            }
            // The Worker is publicly addressable. Never expose it as an unauthenticated
            // generic HTTP proxy; Apps Script forwards this shared secret server-side.
            const configuredKey = CONFIGURED_RELAY_AUTH_KEY !== "STRONG_SECRET_KEY"
                ? CONFIGURED_RELAY_AUTH_KEY : "";
            const relayAuthKey = (env && env.RELAY_AUTH_KEY) || configuredKey;
            const workerUrl = (env && env.WORKER_URL) || DEFAULT_WORKER_URL;
            if (!relayAuthKey) return json({ e: "relay authentication is not configured" }, 503);
            if (request.headers.get("x-relay-auth") !== relayAuthKey) {
                return json({ e: "unauthorized" }, 401);
            }
            const declaredLength = Number(request.headers.get("content-length") || 0);
            if (Number.isFinite(declaredLength) && declaredLength > MAX_REQUEST_BYTES) {
                return json({ e: "request too large" }, 413);
            }
            const rawBody = await readTextLimited(request, MAX_REQUEST_BYTES);
            if (rawBody === null) return json({ e: "request too large" }, 413);
            let req;
            try { req = JSON.parse(rawBody); }
            catch (_) { return json({ e: "invalid JSON" }, 400); }
            if (!req || typeof req !== "object" || Array.isArray(req)) {
                return json({ e: "invalid request object" }, 400);
            }

            if (typeof req.u !== 'string' || !req.u.trim()) {
                return json({ e: 'missing or invalid url' }, 400);
            }
            if (req.u.length > 2048) return json({ e: 'target URL too long' }, 414);

            const isBlockedAddress = (host) => {
                const h = String(host || '').toLowerCase().replace(/^\[|\]$/g, '');
                if (h === 'localhost' || h.endsWith('.localhost') || h.endsWith('.local') ||
                    h.endsWith('.internal') || h.endsWith('.test') || h.endsWith('.invalid') ||
                    h.endsWith('.example') || h === 'metadata.google.internal' ||
                    h === '::' || h === '::1' || h.startsWith('::ffff:') ||
                    h.startsWith('fe8') || h.startsWith('fe9') || h.startsWith('fea') || h.startsWith('feb') ||
                    h.startsWith('fc') || h.startsWith('fd') || h.startsWith('ff')) return true;
                // URL.hostname canonicalizes IPv6 literals before this check. Only
                // global-unicast 2000::/3 is potentially public; exclude IETF special,
                // documentation, 6to4, benchmarking and well-known NAT64 ranges.
                if (h.includes(':')) {
                    const words = h.split(':');
                    const first = Number.parseInt(words[0] || '0', 16);
                    const second = Number.parseInt(words[1] || '0', 16);
                    if (!Number.isFinite(first) || (first & 0xe000) !== 0x2000) return true;
                    if (first === 0x2001 && (second <= 0x01ff || second === 0x0db8)) return true;
                    if (first === 0x2002 || first === 0x3fff) return true;
                    if (first === 0x0064 && second === 0xff9b) return true;
                    if (first === 0x0100 && second === 0) return true;
                }
                const octets = h.split('.');
                if (octets.length === 4 && octets.every(x => /^\d{1,3}$/.test(x) && Number(x) <= 255)) {
                    const [a, b, c] = octets.map(Number);
                    if (a === 0 || a === 10 || a === 127 || a >= 224 ||
                        (a === 100 && b >= 64 && b <= 127) ||
                        (a === 169 && b === 254) ||
                        (a === 172 && b >= 16 && b <= 31) ||
                        (a === 192 && (b === 0 || b === 168)) ||
                        (a === 192 && b === 0 && c === 2) ||
                        (a === 192 && b === 88 && c === 99) ||
                        (a === 198 && (b === 18 || b === 19 || (b === 51 && c === 100))) ||
                        (a === 203 && b === 0 && c === 113)) return true;
                }
                return false;
            };

            const validationError = (url) => {
                if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password) {
                    return 'unsupported target URL';
                }
                if (url.port && !['80', '443'].includes(url.port)) return 'unsupported target port';
                const host = url.hostname.toLowerCase().replace(/^\[|\]$/g, '');
                if (isBlockedAddress(host)) return 'private, reserved or local target blocked';
                let workerHost = "";
                try {
                    workerHost = new URL(/^https?:\/\//i.test(String(workerUrl))
                        ? String(workerUrl) : "https://" + String(workerUrl)).hostname.toLowerCase();
                } catch (_) {}
                if (workerHost && (host === workerHost || host.endsWith('.' + workerHost))) {
                    return 'self-fetch blocked';
                }
                return null;
            };

            let targetUrl;
            try { targetUrl = new URL(req.u); }
            catch (_) { return json({ e: 'bad target URL' }, 400); }
            const initialError = validationError(targetUrl);
            if (initialError) return json({ e: initialError }, 400);

            // Validate and normalize every request before either the upstream or direct
            // path sees it. Otherwise malformed methods/headers were forwarded upstream
            // even though the direct path rejected them.
            if (req.m != null && typeof req.m !== 'string') {
                return json({ e: 'invalid HTTP method' }, 400);
            }
            const method = (req.m || 'GET').toUpperCase();
            if (!['GET', 'HEAD', 'POST', 'PUT', 'PATCH', 'DELETE', 'OPTIONS'].includes(method)) {
                return json({ e: 'unsupported HTTP method' }, 405);
            }
            if (req.r != null && typeof req.r !== 'boolean') {
                return json({ e: 'invalid redirect option' }, 400);
            }
            if (req.f != null && req.f !== 0 && req.f !== 1) {
                return json({ e: 'invalid forward option' }, 400);
            }
            const headers = new Headers();
            if (req.h != null && (typeof req.h !== 'object' || Array.isArray(req.h))) {
                return json({ e: 'invalid request headers' }, 400);
            }
            if (req.h) {
                const entries = Object.entries(req.h);
                if (entries.length > 64) return json({ e: 'too many request headers' }, 400);
                for (const [k, v] of entries) {
                    if (!/^[!#$%&'*+.^_`|~0-9A-Za-z-]+$/.test(k)) {
                        return json({ e: 'invalid request header name' }, 400);
                    }
                    if (['host', 'connection', 'content-length', 'transfer-encoding',
                         'proxy-connection', 'proxy-authorization', 'x-relay-auth'].includes(k.toLowerCase())) continue;
                    if (typeof v === 'string' || typeof v === 'number') {
                        const value = String(v);
                        if (value.length > 8192) return json({ e: 'request header too large' }, 413);
                        try { headers.set(k, value); }
                        catch (_) { return json({ e: 'invalid request header' }, 400); }
                    } else {
                        return json({ e: 'invalid request header value' }, 400);
                    }
                }
            }
            if (req.ct != null) {
                if (typeof req.ct !== 'string' || req.ct.length > 256 || /[\r\n]/.test(req.ct)) {
                    return json({ e: 'invalid content type' }, 400);
                }
                if (!headers.has('content-type')) {
                    try { headers.set('content-type', req.ct); }
                    catch (_) { return json({ e: 'invalid content type' }, 400); }
                }
            }
            let body = null;
            if (req.b != null && req.b !== '') {
                if (typeof req.b !== 'string' || req.b.length > Math.ceil(MAX_REQUEST_BYTES * 4 / 3) + 8) {
                    return json({ e: 'request body too large' }, 413);
                }
                try { body = Uint8Array.from(atob(req.b), c => c.charCodeAt(0)); }
                catch (_) { return json({ e: 'invalid base64 body' }, 400); }
                if (body.byteLength > MAX_REQUEST_BYTES) return json({ e: 'request body too large' }, 413);
            }
            if ((method === 'GET' || method === 'HEAD') && body && body.byteLength) {
                return json({ e: 'GET/HEAD request body is not supported' }, 400);
            }

            const upstreamUrl = (env && env.UPSTREAM_FORWARDER_URL) || '';
            // f === 1: forward; f === 0: skip; missing: legacy client → forward (compat).
            const wantForward = (req.f === 1) || (req.f === undefined);
            if (upstreamUrl && wantForward) {
                const safeHeaders = Object.fromEntries(headers.entries());
                const normalizedRequest = {
                    u: targetUrl.toString(),
                    m: method,
                    h: safeHeaders,
                    b: req.b || '',
                    ct: req.ct,
                    r: req.r,
                    // The configured upstream is the terminal forwarder; never recurse.
                    f: 0
                };
                const upstreamResp = await forwardViaUpstream(normalizedRequest, env, upstreamUrl);
                if (upstreamResp) return upstreamResp;
                // fall through to direct fetch only when fail-mode is open
            }
            headers.set('x-relay-hop', '1');

            const controller = new AbortController();
            const timer = setTimeout(() => controller.abort(), DEFAULT_UPSTREAM_TIMEOUT_MS);
            let resp;
            let currentMethod = method;
            let currentBody = body;
            let currentHeaders = headers;
            try {
                for (let hop = 0; hop <= 5; hop++) {
                    const fetchOptions = {
                        method: currentMethod,
                        headers: currentHeaders,
                        body: (currentMethod === 'GET' || currentMethod === 'HEAD') ? undefined : currentBody,
                        redirect: 'manual',
                        signal: controller.signal
                    };
                    resp = await fetch(targetUrl.toString(), fetchOptions);
                    const isRedirect = [301, 302, 303, 307, 308].includes(resp.status);
                    if (!isRedirect || req.r === false) break;
                    const location = resp.headers.get('location');
                    if (!location || hop === 5) break;
                    let next;
                    try { next = new URL(location, targetUrl); }
                    catch (_) {
                        try { await resp.body?.cancel(); } catch (_) {}
                        return json({ e: 'invalid redirect target' }, 502);
                    }
                    const redirectError = validationError(next);
                    if (redirectError) {
                        try { await resp.body?.cancel(); } catch (_) {}
                        return json({ e: 'redirect blocked: ' + redirectError }, 502);
                    }
                    if ((resp.status === 303 && currentMethod !== 'HEAD') ||
                        ((resp.status === 301 || resp.status === 302) && currentMethod === 'POST')) {
                        currentMethod = 'GET';
                        currentBody = null;
                        currentHeaders.delete('content-type');
                        currentHeaders.delete('content-length');
                    }
                    if (next.origin !== targetUrl.origin) {
                        // Never carry credentials to a different origin on a manual redirect.
                        for (const name of ['authorization', 'cookie', 'x-api-key',
                            'x-auth-token', 'x-forwarded-authorization']) currentHeaders.delete(name);
                    }
                    try { await resp.body?.cancel(); } catch (_) {}
                    targetUrl = next;
                }
            } finally {
                clearTimeout(timer);
            }

            // Stream the response with a hard cap and a separate body-read timeout.
            // The headers may arrive quickly while the upstream body stalls indefinitely.
            const bodyTimer = setTimeout(() => controller.abort(), DEFAULT_UPSTREAM_TIMEOUT_MS);
            const chunks = [];
            let total = 0;
            try {
                if (resp.body) {
                    const reader = resp.body.getReader();
                    while (true) {
                        const { done, value } = await reader.read();
                        if (done) break;
                        total += value.byteLength;
                        if (total > MAX_RESPONSE_BYTES) {
                            await reader.cancel();
                            return json({ e: 'upstream response too large' }, 413);
                        }
                        chunks.push(value);
                    }
                }
            } finally {
                clearTimeout(bodyTimer);
            }
            const uint8 = new Uint8Array(total);
            let offset = 0;
            for (const chunk of chunks) { uint8.set(chunk, offset); offset += chunk.byteLength; }
            let binary = '';
            const chunkSize = 0x8000;
            for (let i = 0; i < uint8.length; i += chunkSize) {
                binary += String.fromCharCode.apply(null, uint8.subarray(i, i + chunkSize));
            }
            const base64 = btoa(binary);

            const responseHeaders = {};
            resp.headers.forEach((v, k) => {
                responseHeaders[k] = v;
            });

            return json({
                s: resp.status,
                h: responseHeaders,
                b: base64
            });

        } catch (err) {
            return json({ e: String(err) }, 500);
        }
    }
};

async function readTextLimited(request, maxBytes) {
    if (!request.body) return '';
    const reader = request.body.getReader();
    const chunks = [];
    let total = 0;
    try {
        while (true) {
            const { done, value } = await reader.read();
            if (done) break;
            total += value.byteLength;
            if (total > maxBytes) {
                try { await reader.cancel(); } catch (_) {}
                return null;
            }
            chunks.push(value);
        }
    } finally {
        try { reader.releaseLock(); } catch (_) {}
    }
    const bytes = new Uint8Array(total);
    let offset = 0;
    for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
    return new TextDecoder('utf-8', { fatal: false }).decode(bytes);
}

async function forwardViaUpstream(req, env, upstreamUrl) {
    const failMode = (env.UPSTREAM_FAIL_MODE || "closed").toLowerCase();
    const timeoutMs = parseInt(env.UPSTREAM_TIMEOUT_MS, 10) || DEFAULT_UPSTREAM_TIMEOUT_MS;
    const authKey = env.UPSTREAM_AUTH_KEY || "";

    let parsed;
    try {
        parsed = new URL(upstreamUrl);
    } catch (_) {
        return upstreamFailure("invalid UPSTREAM_FORWARDER_URL", failMode);
    }
    if (parsed.protocol !== "https:") {
        return upstreamFailure("UPSTREAM_FORWARDER_URL must be https://", failMode);
    }
    const workerUrl = (env && env.WORKER_URL) || DEFAULT_WORKER_URL;
    let workerHost = "";
    try {
        workerHost = new URL(/^https?:\/\//i.test(workerUrl) ? workerUrl : "https://" + workerUrl).hostname.toLowerCase();
    } catch (_) {}
    if (workerHost && parsed.hostname.toLowerCase() === workerHost) {
        return upstreamFailure("self-forward blocked", failMode);
    }
    if (!authKey) {
        return upstreamFailure("UPSTREAM_AUTH_KEY missing", failMode);
    }

    const payload = {
        u: req.u,
        m: req.m,
        h: req.h,
        b: req.b,
        ct: req.ct,
        r: req.r,
        f: 0 // This upstream is the terminal forwarder; prevent a forwarding loop.
    };

    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), timeoutMs);

    try {
        const resp = await fetch(upstreamUrl, {
            method: "POST",
            headers: {
                "content-type": "application/json",
                "x-upstream-auth": authKey
            },
            body: JSON.stringify(payload),
            signal: controller.signal
        });

        if (!resp.ok) {
            return upstreamFailure("forwarder status " + resp.status, failMode);
        }

        // Bound both time and memory while reading the upstream response body.
        // A fast header followed by an endless/huge body must not exhaust the Worker.
        const reader = resp.body?.getReader();
        const chunks = [];
        let total = 0;
        if (reader) {
            while (true) {
                const { done, value } = await reader.read();
                if (done) break;
                total += value.byteLength;
                if (total > MAX_RESPONSE_BYTES) {
                    await reader.cancel();
                    return upstreamFailure("forwarder response too large", failMode);
                }
                chunks.push(value);
            }
        }
        const bytes = new Uint8Array(total);
        let offset = 0;
        for (const chunk of chunks) {
            bytes.set(chunk, offset);
            offset += chunk.byteLength;
        }
        return new Response(bytes, {
            status: 200,
            headers: { "content-type": "application/json" }
        });
    } catch (err) {
        return upstreamFailure(String(err && err.message || err), failMode);
    } finally {
        clearTimeout(timer);
    }
}

function upstreamFailure(reason, failMode) {
    if (failMode === "open") {
        console.warn("upstream forwarder failed (falling back to direct):", reason);
        return null; // signals caller to fall through to direct fetch
    }
    return json({ e: "upstream forwarder failed: " + reason }, 502);
}

function json(obj, status = 200) {
    return new Response(JSON.stringify(obj), {
        status,
        headers: {
            "content-type": "application/json"
        }
    });
}
