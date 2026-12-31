## Deployment Patterns

Lykn's compiled output is standard JavaScript. Any JavaScript deployment mechanism works. This section is brief because it should be — deployment is the least Lykn-specific part of the entire pipeline.

### CLI Tool

Deno can compile JavaScript to a self-contained binary. No Deno installation required on the target machine.

```bash
deno compile --allow-read --output mdify target/lykn/build/mdify/mod.js
```

The reader will build exactly this in Ch 42 — a Markdown-to-HTML converter called `mdify`. The compiled binary includes the Deno runtime, so it runs anywhere without dependencies.

### Server

Two options: Deno Deploy for managed hosting, or self-hosted with the Deno runtime.

```bash
# Deno Deploy — managed, edge-distributed
deployctl deploy --project=shortn target/lykn/build/shortn/mod.js

# Self-hosted — just run it
deno run --allow-net --allow-read target/lykn/build/shortn/mod.js
```

The reader will build this in Ch 43 — a URL shortener called `shortn`. The deployment is the same as any Deno server deployment, because the compiled output is the same as any Deno server code.

### Browser App

For the complete Chapter 44 deployment example, compile the three files
and copy the HTML as shown in Building for Deployment. From the producer
directory, copy the whole site to the separate consumer.

```bash
mkdir -p ../consumer/target/site
cp -R target/site/. ../consumer/target/site/
```

The copied tree preserves the HTML, relative module imports and accompanying
declarations. See [Building for Deployment](../../part8/chapter38/6-deploy.html)
for the explicit file compilation and separate consumer recipe in Chapter 44.
Workspace staging carries runtime configuration and serves a different purpose
from copying a browser's static assets.

### The Pattern

All three deployment targets share the same upstream pipeline: check, compile, lint, test, verify documentation. The only difference is the final step — what you do with the JavaScript under `target/lykn/build/` or the package staging under `target/lykn/dist/`. A CLI tool compiles to a binary. A server runs on Deno. A browser app ships as static files. The pipeline doesn't care which one you choose.

## Portable workspace staging

An ordinary staged workspace can carry root and member runtime mappings
alongside its packages. This example uses a member-local helper and a
cross-member root target. Create a fresh directory and its producer layout.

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
{"name":"@example/app","version":"1.0.0","exports":"./main.js",
 "imports":{"local/part.js":"./part.lykn"}}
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
`@lykn/local/part.js`. The member's generated config maps that spelling
to `./part.js`, alongside its original local alias. Copying one package
alone would lose the root mappings. See
[Member imports and staged npm metadata](../chapter30/5-project-structure.html)
for member bases and precedence. Mapped build paths must be free of symlinks.
For native addons, follow the [native addon recipe](../../part7/tooling32/2-native.html)
for the selected platform library and scoped permissions. Deno may prepare
cached dependencies in `node_modules` when the policy requires it.

## Local package payloads

For a dependency-free package, you can inspect the local npm-compatible
boundary separately from the whole Deno workspace. Create a fresh directory
and layout with

```sh
mkdir package-demo
cd package-demo
mkdir -p producer/packages/answers/nested consumer
```

Save this as `producer/project.json`.

```json
{"workspace":["./packages/answers"],"imports":{}}
```

Save this as `producer/packages/answers/deno.json`.

```json
{"name":"@example/answers","version":"1.0.0",
 "exports":{".":"./entry.lykn","./helper":"./nested/helper.lyk"},
 "lykn":{"kind":"runtime"}}
```

Save these three programs as `producer/packages/answers/entry.lykn`,
`producer/packages/answers/private.lykn` and
`producer/packages/answers/nested/helper.lyk` respectively.

```lisp
(import "./private.lykn" (secret))
(import "./nested/helper.lyk" (helper))
(exports answer)
(bind answer (+ secret helper))
```

```lisp
(exports secret)
(bind secret 35)
```

```lisp
(exports helper)
(bind helper 7)
```

Stage from the producer and inspect the generated `package.json`.

```sh
cd producer
lykn dist
cat target/lykn/dist/answers/package.json
```

The `exports` map names `./entry.js` and `./nested/helper.js` under `.`
and `./helper`. `main` names `./entry.js`. The literal `files` list also
includes `private.js`, which the entry imports. The generated metadata file
itself accompanies the payload. Copy those files into a fresh consumer layout
with the following commands.

```sh
mkdir -p ../consumer/node_modules/@example/answers/nested
cp target/lykn/dist/answers/package.json ../consumer/node_modules/@example/answers/
cp target/lykn/dist/answers/entry.js target/lykn/dist/answers/private.js ../consumer/node_modules/@example/answers/
cp target/lykn/dist/answers/nested/helper.js ../consumer/node_modules/@example/answers/nested/
cd ../consumer
```

Save `{"nodeModulesDir":"manual"}` as `project.json` and this as
`package.json`.

```json
{"private":true,"type":"module","dependencies":{"@example/answers":"1.0.0"}}
```

Save these programs as `root.lykn`, `helper.lykn` and `private.lykn`.

```lisp
(import "@example/answers" (answer))
(if (not (= answer 42)) (throw (new Error "Expected 42")))
(console:log answer)
```

```lisp
(import "@example/answers/helper" (helper))
(if (not (= helper 7)) (throw (new Error "Expected 7")))
(console:log helper)
```

```lisp
(import "@example/answers/private.js" (secret))
(console:log secret)
```

Compile and run the first two programs using the local package metadata.

```sh
mkdir -p target
lykn compile root.lykn -o target/root.js
lykn compile helper.lykn -o target/helper.js
lykn compile private.lykn -o target/private.js
lykn run --no-prompt --cached-only target/root.js
lykn run --no-prompt --cached-only target/helper.js
lykn run --no-prompt --cached-only target/private.js
```

The first two runs print `42` and `7`. The last fails with
`ERR_PACKAGE_PATH_NOT_EXPORTED` even though `private.js` is present in the
payload. This exercises the public export map through Deno's npm-compatible
resolution. It does not test `main` fallback, npm packing or registry
publication. The earlier workspace exercise keeps the generated root config;
this consumer uses the package metadata without that workspace's mappings.
