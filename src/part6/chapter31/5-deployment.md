## Deployment Patterns

Lykn's compiled output is standard JavaScript. Any JavaScript deployment mechanism works. This section is brief because it should be — deployment is the least Lykn-specific part of the entire pipeline.

### CLI Tool

Deno can compile JavaScript to a self-contained binary. No Deno installation required on the target machine.

```bash
deno compile --allow-read --output mdify target/lykn/build/mdify/mod.js
```

The reader will build exactly this in Ch 36 — a Markdown-to-HTML converter called `mdify`. The compiled binary includes the Deno runtime, so it runs anywhere without dependencies.

### Server

Two options: Deno Deploy for managed hosting, or self-hosted with the Deno runtime.

```bash
# Deno Deploy — managed, edge-distributed
deployctl deploy --project=shortn target/lykn/build/shortn/mod.js

# Self-hosted — just run it
deno run --allow-net --allow-read target/lykn/build/shortn/mod.js
```

The reader will build this in Ch 37 — a URL shortener called `shortn`. The deployment is the same as any Deno server deployment, because the compiled output is the same as any Deno server code.

### Browser App

Static files. Copy them to a web server or CDN.

```bash
cp index.html target/lykn/build/browser-app/mod.js /var/www/html/app.js
```

The reader will build this in Ch 38 — a browser UI for the `shortn` server. The deployment is a file copy. The compiled JavaScript runs in any modern browser with no build step beyond what `lykn compile` already did.

### The Pattern

All three deployment targets share the same upstream pipeline: check, compile, lint, test, verify documentation. The only difference is the final step — what you do with the JavaScript under `target/lykn/build/` or the package staging under `target/lykn/dist/`. A CLI tool compiles to a binary. A server runs on Deno. A browser app ships as static files. The pipeline doesn't care which one you choose.

## Portable workspace staging

An ordinary staged workspace can carry root runtime mappings alongside
its packages. This small example uses a local prefix and an exact source
target. Create a fresh directory and its producer layout.

```sh
mkdir portable-demo
cd portable-demo
mkdir -p producer/packages/app producer/lib/math
```

Save this as `producer/project.json`.

```json
{
  "workspace": ["./packages/app", "./lib/math"],
  "nodeModulesDir": "none",
  "imports": {
    "local/": "./packages/app/",
    "answer": "./lib/math/answer.lyk"
  }
}
```

Save these two package descriptions as `producer/packages/app/deno.json`
and `producer/lib/math/deno.json` respectively.

```json
{"name":"@example/app","version":"1.0.0","exports":"./main.js"}
```

```json
{"name":"@example/math","version":"1.0.0","exports":"./answer.js"}
```

Save the following programs as `producer/packages/app/part.lykn`,
`producer/lib/math/answer.lyk` and `producer/packages/app/main.lykn`.

```lisp
(bind part 20)
(exports part)
```

```lisp
(bind answer 22)
(exports answer)
```

```lisp
(import "local/part.js" (part))
(import "answer" (answer))
(bind total (+ part answer))
(if (not (= total 42)) (throw (new Error "Expected 42")))
(console:log "PASS portable workspace" total)
```

Stage the producer and copy the entire distribution to a fresh destination.
Run from the copied root so Deno selects its generated project config.

```sh
cd producer
lykn dist
cd ..
cp -R producer/target/lykn/dist consumer
cd consumer
lykn run --no-prompt --cached-only app/main.js
```

Expect `PASS portable workspace 42`. The staged root maps `answer` to
`./math/answer.js`. The legacy rewrite of `local/part.js` uses
`@lykn/local/part.js`, which the root config maps to the same staged
app directory. Copying one package alone would lose these root mappings.
Member-local aliases have a separate staging limitation described in
[Member imports and staged npm metadata](../chapter30/5-project-structure.html).
An exact shared external alias can override the root in its member.
Other overlapping root and member aliases fail staging, including
unresolved prefix overlaps. Mapped build paths must be free of symlinks.
For native addons, follow the [native addon recipe](../chapter30/4-lykn-cli.html)
for the selected platform library and scoped permissions. Deno may prepare
cached dependencies in `node_modules` when the policy requires it.
