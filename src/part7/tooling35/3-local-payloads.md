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
