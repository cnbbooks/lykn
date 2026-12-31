## `lykn add` — Add a library

An ordinary add records a registry library in the nearest owning `project.json`.
Start with a fresh project and add a pinned library from a nested directory.

```sh
lykn new add-example
cd add-example
mkdir -p packages/add-example/nested
cd packages/add-example/nested
lykn add npm:astring@1.9.0
cd ../../..
```

The root `imports` now contains `astring` and `astring/`, pointing to
`npm:astring@1.9.0` and `npm:astring@1.9.0/`. The member's `deno.json` keeps
its package metadata. Omit the version to look up the latest release and record
its exact version. JSR libraries use the same command with a `jsr:@scope/name`
specifier.

Save this as `main.lykn` in the project root. Astring generates JavaScript
source from an abstract syntax tree.

```lisp
(import "astring" (generate))
(console:log (generate (obj :type "Literal" :value 42)))
```

```sh
lykn run --no-prompt main.lykn
```

The result is `42`. Repeating the same add keeps the existing pair. Preparation
uses the committed root config and its directory, leaving a local development
overlay alone. Deno follows `nodeModulesDir` and the configured lock settings.
It may update the selected lock and create `node_modules`; inspect those changes
with the import map. A failed latest lookup leaves imports unchanged. A failure
after the pair is written leaves it in `project.json` and exits unsuccessfully.
Correct the cause and retry, or remove both aliases when abandoning the add.

For a failure example in this disposable project, try a package name that does
not exist. The command should report the registry error and leave the requested
pair written.

```sh
lykn add npm:lykn-p12-missing-package-261217-cc01@1.0.0
```

Remove `lykn-p12-missing-package-261217-cc01` and its slash alias from the root
imports before continuing. Use `lykn plugin add` for a project command.

