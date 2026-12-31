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
[Member imports and staged npm metadata](../../part6/chapter30/5-project-structure.html)
for member bases and precedence. Mapped build paths must be free of symlinks.
For native addons, follow the [native addon recipe](../tooling32/2-native.html)
for the selected platform library and scoped permissions. Deno may prepare
cached dependencies in `node_modules` when the policy requires it.

