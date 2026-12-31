## Inspecting npm dependency metadata

A member can use any source alias for a registry package. Its own
`deno.json` imports supply the npm dependencies in the staged
`package.json`. An exact alias and a slash alias for the same package
and version produce one dependency. A subpath stays out of the package
name and version. Different literal versions for the same package fail
staging. Version text is preserved, including spaces inside a range.
Lykn does not resolve the range or check the package's exports here.

Try a small producer and a separate consumer. Create a directory
`producer`. In `producer/project.json` put

```json
{"workspace":["./packages/npm-check"],"imports":{},"nodeModulesDir":"auto"}
```

In `producer/packages/npm-check/deno.json` put

```json
{
  "name": "@example/npm-check",
  "version": "0.0.0",
  "exports": "./mod.js",
  "lykn": {"kind": "runtime"},
  "imports": {
    "generator": "npm:astring@1.9.0",
    "generator/": "npm:astring@1.9.0/"
  }
}
```

Save this as `producer/packages/npm-check/mod.lykn`. It checks the
generated code, so a missing or incorrect dependency fails the run.

```lisp
(import "generator" (generate))
(bind result (generate (obj :type "Literal" :value 42)))
(if (!= result "42") (throw (new Error "Expected astring to generate 42")))
```

From the producer directory run

```sh
lykn dist
cp -R target/lykn/dist ../consumer
cd ../consumer
lykn run --no-prompt --cached-only npm-check/mod.js
```

Use a fresh destination for the copy. Inspect
`npm-check/package.json` for the single `astring` dependency at
`1.9.0` and `npm-check/deno.json` for the `generator` mapping.
The run uses the staged workspace configuration and needs a warm Deno
cache containing that version. A missing cached dependency fails with
`--cached-only`. This example exercises the root export of astring on the
local Deno setup. Other subpaths require actual package exports. With
`nodeModulesDir` set to `auto`, Deno prepares the cached package in the
consumer's `node_modules` directory and may report its initialization.
The example runs no separate npm command and publishes nothing.

The member's generated config retains the source alias `generator`.
Its npm metadata records the registry identity `astring` and version.
The staged program resolves through the member mapping, without an
import-map entry supplied by the consumer.

For ordinary runtime and tooling packages, root external npm defaults also
contribute to generated npm metadata. An exact member alias key takes
precedence, including when the member maps it to a non-npm target. Surviving
aliases for the same package must agree on the literal version. Local root
edges do not create registry dependencies. Macro and plugin staging retain
their separate policies. A failed `lykn dist` can leave partial output because
it stages packages sequentially.
