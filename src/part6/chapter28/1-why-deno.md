## Why Deno?

The Lykn toolchain uses Deno for execution. The reasons align with Lykn's own design principles:

**ESM-native** — Lykn compiles authored code to ES modules (Ch 16). Dependencies can use Node-API compatibility internally.

**Single binary** — `deno` is one executable. No `npm install` for the toolchain. Install Deno, clone lykn, build with `cargo` — done.

**Permissions** — programs request access to files, network and environment explicitly as needed. Native libraries require an FFI grant.

**Built-in tools** — test runner, formatter, linter, task runner, and permission model. Lykn wraps the project workflow; Deno supplies the runtime machinery underneath.

**Node.js compatibility** — Deno supports `node:` APIs and `npm:` packages. Use `lykn add` to pin a dependency in the owning project. Some native addons need a local `node_modules` layout and permission for the selected binary. Chapter 32’s [dependency lesson](../../part7/tooling32/2-native.html), in “Native npm addons with lykn add”, shows the setup and its trust boundary.

**Standard library** — `jsr:@std/*` provides vetted, maintained utilities: HTTP servers, path manipulation, assertions, encoding.

### The Daily Workflow

The Lykn developer's commands:

```sh
lykn run packages/my-app/mod.lykn      # compile + run
lykn test                              # compile tests to target/lykn/test/ and run them
lykn build                             # build workspace packages to target/lykn/build/
lykn lint packages/my-app test         # lint Lykn source
deno run --allow-net target/lykn/build/my-app/mod.js  # run built JS directly when teaching Deno
```
