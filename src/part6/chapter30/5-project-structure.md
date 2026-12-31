## Putting Together a Project

`lykn new` generates a workspace with this structure:

```text
my-app/
  project.json              ← workspace imports and metadata
  README.md
  LICENSE                    ← Apache-2.0
  bin/
    lykn                    ← project-local CLI binary
  packages/
    my-app/
      deno.json             ← package config (name, version, exports, lykn.kind)
      mod.lykn              ← main module
      auth/
      users/
  test/
    mod_test.lykn            ← starter test using @lykn/testing
  target/lykn/              ← generated build/test/dist output
  .gitignore
```

### Workspaces

Lykn projects use workspaces by default — each package lives under `packages/`. This scales from a single module to a multi-package monorepo without restructuring. The root `project.json` holds runtime imports and settings. Each member's `deno.json` describes its package identity and exports.

### Adding a library from a member

In the `add-example` project from the [library lesson](../../part7/tooling32/1-add.html), run the
following from the project root. The nested directory belongs to the same
workspace.

```sh
cd packages/add-example/nested
lykn add npm:astring@1.9.0
cd ../../..
lykn run --no-prompt main.lykn
```

The program prints `42`. Inspect `project.json` to see the exact `astring` and
`astring/` imports. The member metadata stays in its own `deno.json`. A nested
independent project with its own `project.json` would own its own add instead.
Ordinary add uses the committed owner config for preparation, leaving
`project.local.json` alone. Deno may update the configured lock and create
`node_modules` according to the owner's settings. A custom relative lock path
is resolved by Deno from that config, and locking can be disabled.

If preparation fails after the import pair is written, inspect the diagnostic
and retry after correcting the cause. Remove both aliases if abandoning the
dependency. A failed latest-version lookup happens before the import update.

### The Workflow

```sh
lykn new my-app                    # create
cd my-app
lykn run packages/my-app/mod.lykn   # develop
lykn build                         # build to target/lykn/build/
lykn test                          # verify tests under target/lykn/test/
lykn dist                          # stage target/lykn/dist/<pkg>/
lykn publish --jsr --dry-run       # verify the package before shipping
```

This workflow uses one root workspace config and package-local metadata.
Registry preparation can create `node_modules` when the configuration calls for
it. Write `.lykn`, run with `lykn run`, test with `lykn test`, build with
`lykn build`, and stage with `lykn dist`.

## Member imports and staged npm metadata

The alias used in source can differ from the registry name. For example,
a member's `deno.json` can map `generator` to `npm:astring@1.9.0` and
`generator/` to `npm:astring@1.9.0/`. Staging emits one
`astring` dependency at `1.9.0`. Subpaths do not change that identity.
Different literal versions for the same package fail staging. Ordinary
runtime and tooling packages also include root external npm defaults in
their generated metadata. A member's exact alias key wins before dependency
identities are normalized. Root local mappings do not create npm dependencies.

The [Dependency metadata lesson](../../part7/tooling35/1-metadata.html) shows a complete producer and relocated
consumer using `generator` as the source alias under Inspecting npm
dependency metadata.

The following source uses the member's `generator` alias. The fence checks
compilation. The generated member config carries that alias, so the
relocated program can resolve it. The npm dependency metadata records the
registry identity separately.

For a whole ordinary workspace, raw root runtime imports are written to the
generated root config, with local targets mapped to their owning staged
outputs. Explicit `nodeModulesDir` policy travels with that config. The
development overlay and unrelated root settings do not travel. Keep the
entire staged workspace together when running the
[Portable workspace staging](../../part7/tooling35/2-portable-workspace.html) example.
Each member's raw imports travel to its generated `deno.json` at the
member's base. A local target must resolve to a live output owned by that
member. A `.lykn` or `.lyk` target becomes its `.js` output, and an
owned `.js` spelling can refer to source before the build exists.
Deno resolves exact and prefix mappings at the member and root bases.
Legacy rewritten root prefixes receive matching member aliases for
the emitted spelling. Conflicting explicit and generated aliases fail
staging, as do missing, escaping, symlinked or nested-owner targets.

```lisp
(import "generator" (generate))
(bind result (generate (obj :type "Literal" :value 42)))
(if (!= result "42") (throw (new Error "Expected generator to produce 42")))
```
