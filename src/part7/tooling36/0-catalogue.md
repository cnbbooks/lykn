### Add an existing plugin

You can try a published command before making one. Start with a separate
consumer project, then ask the installer to show the proposed registration:

```sh
mkdir -p plugin-work
lykn new public-consumer --path plugin-work
cd plugin-work/public-consumer
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-tool --dry-run
```

The dry run identifies the exact JSR version, the import key
`plugin-fixture`, export `./cli`, installed command `fixture-tool`, and the
provider's greeting asset. It writes no consumer lock, package cache or
registration. After inspecting that plan, install and try the actual fixture:

```sh
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-tool
# After that online add has prepared this selected package:
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-tool --offline
lykn plugin list
lykn --help
lykn fixture-tool Ada
```

The fixture prints `Hello, Ada!`. `lykn --help` lists `fixture-tool`; the
provider's own arguments are passed to it, so the host does not invent a
provider-specific help screen.

The installer edits `project.json` for you. The following is a shortened
excerpt of the generated result, not a block to paste into a consumer:

```json
{
  "imports": {
    "plugin-fixture": "jsr:@lykn/plugin-fixture@0.1.0"
  },
  "lykn": {
    "plugins": {
      "version": 1,
      "commands": [{
        "name": "fixture-tool",
        "provider": {
          "kind": "package",
          "dependency": "plugin-fixture",
          "entrypoint": "./cli"
        }
      }]
    }
  }
}
```

The import makes the package available to ordinary project tooling. The
registration is the separate choice to expose one package export as a Lykn
command. The real generated registration also stores its summary and bounded
runtime arguments, including a read grant for the verified greeting asset.
The consumer's `lykn.plugins.lock.json` records the exact package pin,
integrity, selected export and prepared dependency graph. Verified package
files and Deno's runtime cache live under the consumer's generated `target/`
tree; none of these files is handwritten provider source.

### A catalogue is not an invocation

In the consumer's `project.json`, a version-1 catalogue gives each command a
name, a short summary, and one provider. Core command names and aliases are
reserved. If registrations claim a duplicate name, every claimant is disabled;
unrelated valid entries remain usable. Invalid entries are diagnosed rather
than silently substituted.

`lykn --help` and `lykn plugin list` read registration metadata only. They do
not build a provider, fetch a package, or execute it. A provider's own
`--help`, however, is an invocation: `lykn test-plugin --help` runs that
provider. A legacy/manual local registration without `buildPolicy` may build
first; the generated `existing` policy requires an explicit author build. This
small distinction lets the catalogue remain useful when a tool is not ready.

The consumer owns the command name, registration and runtime permission flags;
the provider kind determines where the command comes from:

| Provider kind | What the registration selects | What invocation does |
|---|---|---|
| `executable` | An explicit absolute program path or path relative to the consumer project root, plus optional configured prefix arguments. | Runs that program directly. Lykn neither searches `PATH` nor builds provider source. If the program is a runtime such as Deno, put its flags in the configured arguments; Lykn adds no implicit grants. |
| `lykn-project` | A distinct local project, an exact workspace package and one of its public export keys, such as `./cli`. | A generated registration uses `buildPolicy: "existing"`: it checks the current source declaration, selected canonical build output, and declared assets before running that output with the provider's configuration and lock. A manually authored entry with no `buildPolicy` keeps the legacy auto-build behavior. The consumer supplies `runtimeArgs`; the runtime working directory is the consumer root. |
| `package` | A dependency key in the consumer root `project.json` imports, pinned to one exact JSR package version, plus one public export key. | After `lykn plugin prepare` verifies and prepares the package cache and generated tool lock, runs the selected compiled entry. It does not build provider source. |

For a `lykn-project` provider, its `project.json`, package metadata, lock,
build and local import configuration remain provider-owned. The consumer does
not need to build its own workspace first. With the generated `existing`
policy, Lykn checks the current source declaration, selected output, and
declared asset files. It requires regular, confined files and exact
source-to-built asset bytes; it does not compare source timestamps or hashes.
Rebuild the provider yourself after changing its source. A manual entry that
omits the policy follows the older auto-build path.

On invocation Lykn runs the selected provider output with the provider's
configuration and the consumer's project root as the working directory. The
command tail reaches the child as separate native arguments, including empty
strings, spaces and Unicode. The child inherits stdin, stdout and stderr, and
its numeric exit status is returned. Lykn sets `LYKN` to the executable in use
and provides `LYKN_PLUGIN_CONTEXT` with exactly five fields: `version`,
`command`, `projectRoot`, `invocationCwd`, and `lyknExecutable`.

`runtimeArgs` belongs to the consumer. Lykn adds no implicit Deno grants, and
runtime permissions do not sandbox a provider build on the legacy auto-build
path. With `buildPolicy: "existing"`, rebuilding after source changes is the
author's responsibility; the output check is not a source-freshness guarantee.
Providers are foreground children, not arbitrary process-tree supervisors;
Lykn makes no promise to clean up every descendant a provider might start.

