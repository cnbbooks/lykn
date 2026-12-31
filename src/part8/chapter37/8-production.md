## Production Notes

**Deno Deploy**: upload the compiled JS to Deno's serverless platform. KV works natively. No server management.

**Self-hosted**: run behind a reverse proxy (nginx, Caddy) that handles TLS. Use the `PORT` environment variable.

**Compiled binary**: `deno compile --allow-net --unstable-kv --output shortn dist/shortn.js` produces a single executable with Deno embedded. No Deno installation required on the target.

Native npm addons need separate deployment assessment. Check the target
platform's selected binary, its layout and permissions, and the application's
database storage and backup requirements. Deno's read/write scopes do not
sandbox native system calls after a library is trusted. Chapter 32’s
[dependency lesson](../../part7/tooling32/2-native.html), in “Native npm addons with
lykn add”, shows scoped loading and a read-only verifier. It does not establish
serverless or compiled-binary portability.

### What's Missing

- No authentication (anyone can shorten any URL)
- No rate limiting (vulnerable to abuse)
- Logs go to stdout (no rotation)
- Single instance only (no horizontal scaling without external state)

These are real gaps. A production URL shortener would address all of them. For the purpose of this book — demonstrating that Lykn can build a real server — `shortn` is complete.
