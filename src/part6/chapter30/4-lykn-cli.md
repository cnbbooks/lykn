## The `lykn` CLI

The current command surface:

```text
lykn language toolchain

Commands:
  fmt      Format .lykn files
  check    Check .lykn source semantics
  compile  Compile .lykn to JavaScript
  run      Run a .lykn or .js file
  test     Run tests via Deno
  lint     Lint Lykn source for idiom/style issues
  new      Create a new lykn project
  build    Build workspace packages to target/lykn/build/
  dist     Stage workspace packages into target/lykn/dist/ for publishing
  add      Add an exact-pinned registry dependency to project.json
  link     Point a dependency at a local build for development
  unlink   Remove a local override
  publish  Publish package(s)
  plugin   Inspect registered plugin commands
```

### `lykn new`

Scaffolds a new project with workspace structure, `project.json`, package metadata, starter tests, and a project-local binary:

```sh
lykn new my-app
```

### `lykn run`

Compiles and executes in one step:

```sh
lykn run packages/my-app/mod.lykn
lykn run packages/my-app/mod.lykn -- --port 3000
```

### `lykn build`

Builds workspace packages into `target/lykn/build/`:

```sh
lykn build
```

Use this when you want generated JavaScript on disk for Deno APIs, JS interop, deployment inspection, or tests that import built package output.

### `lykn test`

Runs the project's test suite via Deno:

```sh
lykn test
lykn test test/forms/
lykn test -- --filter addition
lykn test --docs docs/guides/
lykn test --docs src --fence lisp
```

The compiled tests land under `target/lykn/test/`, never next to source files.

### `lykn compile`

Produces JavaScript output for one file:

```sh
lykn compile packages/my-app/mod.lykn
lykn compile packages/my-app/mod.lykn -o target/lykn/build/my-app/mod.js
lykn compile packages/my-app/mod.lykn --strip-assertions
lykn compile packages/my-app/mod.lykn --kernel-json
```

Use `lykn compile` for inspection and one-off outputs. Use `lykn build` for normal workspace builds.
The file compiler preserves import specifiers and does not copy static assets.
For explicit browser `.js` imports, compile each source to its matching
destination and copy the HTML separately. The complete layout and consumer
controls appear in [Building for Deployment](../../part8/chapter38/6-deploy.html).

Compilation also prints warnings to standard error. Save this example as
`example.lykn`.

```lisp
(bind unused 42)
(console:log "ready")
```

```sh
lykn compile example.lykn
lykn check example.lykn
```

The compile command reports `unused binding 'unused'` on standard error and
still emits JavaScript. A successful `lykn check` reports that the file is OK.
Its successful output does not include the unused-binding warning shown by
`compile`.

### `lykn check` / `lykn fmt` / `lykn lint`

```sh
lykn check packages/my-app/mod.lykn
lykn fmt packages/my-app/mod.lykn
lykn fmt -w packages/my-app/*.lykn test/*.lykn
lykn lint packages/my-app test
```

`lykn lint` is a Lykn-source linter. It does not replace `deno lint` for generated or hand-written JavaScript, and `deno lint` does not replace it for source-language traps.

### `lykn dist` / `lykn publish`

```sh
lykn dist
lykn publish --jsr --dry-run
lykn publish --npm --dry-run
lykn publish --jsr
```

`lykn dist` stages publishable packages under `target/lykn/dist/<pkg>/` with generated metadata. `lykn publish` runs the staging step first unless `--no-build` is passed, and it refuses dirty working trees unless `--allow-dirty` is explicit.

For runtime and tooling packages, `lykn dist` maps declared public source
paths to emitted JavaScript in both metadata files. The npm `exports` map
contains the declared keys, and `main` names the `.` target when one exists.
A helper-only or empty map has no `main`. Omitted or null exports retain the
legacy npm `mod.js` entry only when a current owned output exists; otherwise
the npm map is empty. Deno retains null in this case. Macro modules keep their
generated `VERSION` stub and their separate source-copy behavior.

The generated `files` array lists eligible staged files by relative path,
including private JavaScript and declared plugin assets where applicable.
Package exports govern public imports independently of that list. Inspect
both fields when checking a local payload. See [Local package payloads](../chapter31/5-deployment.html)
for a dependency-free consumer exercise. This local check does not establish
registry publication or npm packing behavior.
Each `files` entry must be a clean UTF-8 relative path. Paths containing
`* ? [ ] { } !` are rejected.

Declaration generation is enabled by default. When a current Lykn module
exports an ADT with `(exports (type Outcome))`, the compiler emits
`outcome.js` and its matching `outcome.d.ts`. `lykn dist`
stages that pair for a declared package entry or subpath, and the generated
literal `files` list includes both files. A JavaScript consumer loads the
same `Outcome` namespace shown in the Module Design example; TypeScript also
loads the adjacent declaration and can use `Outcome` as both a type and a
runtime value. This applies separately to the root entry and each declared
subpath. Genuine JavaScript-only files keep their inference stubs.

For example, expose the Outcome producer from the Module Design lesson at
the package root and save this second producer as `audit.lykn`:

```lisp
(type Audit
  (Recorded :string message))

(exports (type Audit))
```

Give the package these public source paths in its `deno.json`:

```json
{
  "name": "@example/outcomes",
  "version": "1.0.0",
  "exports": {
    ".": "./outcome.lykn",
    "./audit": "./audit.lykn"
  }
}
```

After `lykn build` and `lykn dist`, a consumer imports the root and subpath
as follows:

```ts
import { Outcome } from "@example/outcomes";
import { Audit } from "@example/outcomes/audit";

const reply: Outcome = Outcome.Accepted(3);
const event: Audit = Audit.Recorded("saved");
console.log(reply.tag, event.tag);
```

The generated package manifests map these specifiers to the declared root
and subpath JavaScript outputs; the matching `.d.ts` files beside those
outputs supply their types. Each ADT is declared and explicitly exported in
its own source module. This package-level TypeScript surface does not imply
that one Lykn compilation can infer an imported module's ADT owner.

For an ordinary whole workspace, the generated root `project.json` carries
runtime defaults from the raw root config. External npm, JSR and HTTP(S)
targets retain their spelling. Registered local targets are mapped to their
owned staged outputs, and legacy rewritten prefix imports receive matching
root aliases. Development overlays, tasks and permissions stay outside this
contract. See [Portable workspace staging](../chapter31/5-deployment.html)
for the relocation exercise.

The root's explicit `nodeModulesDir` policy travels with the ordinary
workspace. Set it deliberately when a native dependency needs a local layout.
An absent or null policy leaves Deno's default in effect. Deno also accepts
the legacy boolean forms with a deprecation warning. Native library loading
still requires the scoped permissions described in the native addon recipe.

Each runtime or tooling member's raw imports are written at its own
generated `deno.json` base. Local targets must resolve to live outputs
owned by that member. Deno applies exact and prefix mappings at the
member and root bases. Legacy rewritten root prefixes also receive
matching member aliases for the emitted spelling. Incompatible explicit
and generated aliases fail before staging. Existing mapped build paths
and their ancestors must be free of symlinks, including dangling links.

### `lykn add` — Add a library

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

### One executable, two sorts of work

The `lykn` executable is both the language's ordinary command line and the host
for project tools. A plugin adds a project command such as `lykn test-plugin`,
so there is no second Lykn-specific front door to remember. The project opts in
through `project.json`; the executable does not go rummaging through `PATH` for
a similarly named program.

This borrows useful ideas from several neighbours, each with its own accent.
[Cargo's external subcommands](https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands)
forward the remaining argument tail unchanged and let a tool call back to the
host through the `CARGO` environment variable (or drive its command line). Cargo
also discovers those tools on `PATH` and supplies an extra command-name
argument; Lykn does neither. [Rebar3 plugins](https://rebar3.org/docs/configuration/plugins/)
are configured per project and can expose grouped tasks and provider hooks.
Lykn borrows the idea of project-configured tooling, but its providers are
foreground child processes: Lykn does not add in-process BEAM callbacks or
allow a provider to replace a core command. [GitHub CLI extensions](https://cli.github.com/manual/gh_extension)
also provide external commands, protect core command names, and offer
[`gh extension create`](https://cli.github.com/manual/gh_extension_create)
as a starter. Lykn's `lykn plugin create` supplies a source-only Lykn project.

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

### Make an ordinary provider

Continue in the `public-consumer` project created and used above. The bundled
generator creates the provider beside that consumer; the next commands are
literal transitions from the current directory:

```sh
# Current directory: plugin-work/public-consumer
lykn plugin create test-plugin --path ..
cd ../test-plugin
lykn build
lykn test
lykn dist
cd ../public-consumer
```

The generated name is `test-plugin`. Its package name,
`@your-scope/test-plugin`, is an authoring placeholder: replace it with a
namespace you control before publishing anything. The child is source-only.
The generator does not install Lykn, initialize Git, build the project, or
publish a package. `lykn test` runs the starter's four real tests and resolves
its testing dependency, producing the provider-owned `deno.lock`; review and
keep that actual lock with the source and configuration.

The useful source layout is deliberately small:

```text
test-plugin/
├── project.json
├── packages/test-plugin/
│   ├── deno.json
│   ├── mod.lykn
│   ├── cli.lykn
│   └── templates/greeting.txt
└── test/mod_test.lykn
```

The child keeps the `testing` and `testing/` imports pinned to
`jsr:@lykn/testing@0.5.2` and its subpath prefix. After `lykn build`,
`lykn test` runs the four greeting, default-name, Unicode and empty-name
checks. A dependency-loading failure before those names appear calls for
checking access and resolution. Review and commit the child's actual
`deno.lock` after resolving dependencies. The testing macros emit Deno tests
and an assert import. The test compiler's evaluator uses its own configuration
and frozen lock. Macro acquisition separately resolves and caches source and
may need registry access. See [Running Tests](../chapter29/7-running-tests.html)
for the complete starter test and warm runtime replay.

`mod.lykn` is the pure library surface. Its typed `greet` function returns a
string, with no file or terminal effects, and the top-level `(exports greet)`
declares its named export:

```lisp
;; Pure library function; filesystem and terminal behavior belongs in cli.lykn.
(func greet
  :args (:string prefix :string name)
  :returns :string
  :body (template prefix " " name "!"))

(exports greet)
```

The package metadata separates the ordinary library export `.` from the
command export `./cli`. The source descriptor uses version `2`, names its
public `entrypoints`, and describes each command with a name, selected
entrypoint, summary, and optional requested capabilities. The generated first
revision has no capability request. After registering it below, we will teach
the command to read `GREETING_STYLE`; this is the resulting descriptor:

```json
{
  "lykn": {
    "kind": "tooling",
    "plugin": {
      "version": 2,
      "entrypoints": ["./cli"],
      "assets": ["templates/greeting.txt"],
      "commands": [{
        "name": "test-plugin",
        "entrypoint": "./cli",
        "summary": "Greet a person",
        "capabilities": [
          {"kind": "env", "name": "GREETING_STYLE"}
        ]
      }]
    }
  }
}
```

The source `assets` list is optional and defaults to `[]`; when present, it
lists files shipped with the provider. The generated distribution descriptor
has an `assets` field even when that list is empty. Keep the source metadata
version, the package's own SemVer, and the generated descriptor version
distinct. A version-1 consumer registration is still the catalogue format; it
does not turn a public version-1 package into a version-2 local source plugin.

Capabilities are requests in provider metadata, not permissions already
granted to the running child. The evolved descriptor requests one environment
variable; the installer shows that request, and the consumer explicitly
acknowledges it with `--grant=env=GREETING_STYLE`. The runtime still needs
Deno's matching environment permission. Read, write, and network requests use
the corresponding capability forms; keep their paths or host and port scoped
to what the command needs.
The source forms and consent flow above describe the newer local v2 metadata.
The version-pinned CLI reference below predates that contract and is useful as
a historical manual-registration example, not as the source of v2 capability
bounds.

The CLI reads its asset relative to its own module, not the caller's current
directory. `lykn build`, `lykn test`, and `lykn dist` are the normal project
operations. Build creates runnable output; `dist` stages compiled output,
generated metadata and declared assets under `target/lykn/dist/`. Those files
and locks are generated, not hand-authored.

When authoring your own tool, keep reusable work in the pure library and put
terminal, filesystem and process behavior in the CLI module. Add named exports,
tests for the library contract, an explicit CLI export, and only the assets the
command needs. Keep those assets in package metadata so both build and staging
know about them. For a direct author check, the generated source CLI can also
be run with a narrowly scoped read grant:

```sh
cd ../test-plugin
lykn run --no-prompt \
  --allow-read=target/lykn/build/test-plugin/templates \
  packages/test-plugin/cli.lykn test-command Ada
cd ../public-consumer
```

### Give the consumer the switch

The first provider revision reads its greeting asset only. From the existing
`public-consumer` root, add it as a local command; the installer writes the
consumer registration for you:

```sh
lykn plugin add ../test-plugin
lykn plugin list
lykn --help
lykn test-plugin test-command Ada
```

The greeting prints `test-plugin: Hello, Ada!`. The generated registration
stores `buildPolicy: "existing"`: invocation checks for the built command and
declared assets, but does not build the provider. Rebuild it explicitly after
source changes.

Now add an optional environment request to the `test-plugin` command object in
`packages/test-plugin/deno.json`. This is a property fragment for that object:

```json
"capabilities": [
  {"kind": "env", "name": "GREETING_STYLE"}
]
```

In the generated `packages/test-plugin/cli.lykn`, inside the `test-command`
branch, replace this prefix binding:

```lisp
(bind prefix (raw-prefix:trim))
```

with the environment-backed value:

```lisp
(bind prefix (?? (Deno:env:get "GREETING_STYLE") (raw-prefix:trim)))
```

Build the changed provider, return to the same consumer, and invoke the
previously registered alias with the variable set:

```sh
cd ../test-plugin
lykn build
cd ../public-consumer
GREETING_STYLE='Good morning,' lykn test-plugin test-command Ada
```

This exits with Deno's environment permission error. Rebuilding provider code
does not widen the consumer's existing runtime policy. The provider's new
request must be acknowledged when installing a new alias. `--command` selects
the provider's advertised metadata profile; `--as` only chooses the command
name the consumer invokes. Here one profile is selected explicitly and
registered under a different alias:

```sh
lykn plugin add ../test-plugin --command test-plugin --as styled-plugin --dry-run
lykn plugin add ../test-plugin --command test-plugin --as styled-plugin \
  --runtime-arg=--allow-env=GREETING_STYLE --dry-run
```

Both previews fail with missing consent `--grant=env=GREETING_STYLE`, even
though the second supplies the matching runtime flag. Acknowledge the exact
request and install the alias:

```sh
lykn plugin add ../test-plugin --command test-plugin --as styled-plugin \
  --grant=env=GREETING_STYLE
GREETING_STYLE='Good morning,' lykn styled-plugin test-command Ada
```

This prints exactly `test-plugin: Good morning, Ada!`. The grant acknowledges
the provider's request; Deno enforces the runtime permission when the child
reads the variable. `--command` is an installation selector, not an argument
forwarded to the child. `--as` changes only the consumer-facing alias; without
it, a single selected command uses its declared name. If several provider
profiles are available, select one with `--command`; `--as` does not resolve
that ambiguity. The provider still receives its original argument tail and
the same `LYKN_PLUGIN_CONTEXT` fields.

Repeat the same add; an identical registration is recognized and left
unchanged. Then try a deliberate core-command conflict:

```sh
lykn plugin add ../test-plugin --command test-plugin --as styled-plugin \
  --grant=env=GREETING_STYLE
lykn plugin add ../test-plugin --as fmt --dry-run
```

The identical repeat succeeds without changing `project.json`; `fmt` is
refused because it is reserved by Lykn. Root `lykn --help` and `lykn plugin
list` remain metadata views; `lykn styled-plugin --help` invokes the provider.
The `inspect` action shows its tail as separate values, including an empty
string, a value with spaces, and Unicode, while context keeps `projectRoot` and
`invocationCwd` separate:

```sh
lykn plugin list
lykn --help
lykn styled-plugin inspect "" "two words" "λ"
lykn styled-plugin --help
```

The installer selects one provider-declared profile per add. `--command`
chooses that profile and does not add an argument or context field; with one
applicable profile it is inferred, while multiple profiles require an explicit
selector. A uniquely matching `--entrypoint` can also select a profile. `--as`
only renames the installed command and cannot resolve that ambiguity. A single
selected local profile defaults to its declared name; a package without a
matching declaration uses its package basename.

The project manifest editor preserves object order and exact signed or unsigned
64-bit integers. If any number in `project.json` is decimal, exponent-form,
negative zero, or outside that range, add and dry-run refuse without changing
the file, even when the number belongs to an unrelated setting.

The consumer owns the alias, registration, and runtime grant vector; the
provider owns its source capabilities and build. The consumer's
`lykn.plugins.lock.json` is for prepared registry packages, so this local
provider workflow does not create a package lock.

An unknown tail command follows the same public route and returns status `2`.
Removing the asset-read grant makes the greeting fail with a permission error;
the right repair is to grant that one asset directory, not to widen access.

Adding a local provider does not build it. To see the boundary, make another
small consumer and provider, add the still-unbuilt provider, then invoke it:

```sh
cd ../..
mkdir -p unbuilt-example
lykn new unbuilt-consumer --path unbuilt-example
cd unbuilt-example/unbuilt-consumer
lykn plugin create unbuilt-tool --path ..
lykn plugin add ../unbuilt-tool
lykn unbuilt-tool test-command Ada
```

The add succeeds, but invocation exits `2` because the selected canonical
output does not exist. Build in the provider, return to the consumer, and try
again:

```sh
cd ../unbuilt-tool
lykn build
cd ../unbuilt-consumer
lykn unbuilt-tool test-command Ada
```

The built command then prints `unbuilt-tool: Hello, Ada!`. A provider edit does
not trigger a hidden rebuild under the generated `existing` policy.

If initial destination acquisition fails because the destination already
exists, that path remains unchanged and no new project is created. Once the
creator acquires a new destination directory, a later I/O failure is reported
and the partial new project is retained.

### Share only when you mean to

Local source use needs no registry. If you choose to share a provider, choose a
JSR namespace you own, keep its root import pin exact, and select a public
export key explicitly. `lykn dist` generates the package descriptor from the
metadata and copies declared assets; the provider's real `deno.lock` comes from
the normal source workflow. Commit source, configuration and that lock before
the normal publishing command. No package is published by this walkthrough.

A package consumer uses its root `project.json` import map for one exact JSR
pin and registers the package provider with an explicit `runtimeArgs` policy.
`lykn plugin prepare` generates the consumer's `lykn.plugins.lock.json` and
verified cache from actual registry metadata. Frozen or offline preparation
requires the selected import alias's matching committed pin and entrypoint,
admitted graph state (a null graph is valid for a dependency-free package),
verified local package generation and required Deno dependency material. A warm
global `DENO_DIR` or another alias's graph is not enough. An online repeat can
restore missing prepared state; corrupt selected cache refuses rather than
silently refetching it. Never invent the tool lock or a claim that a placeholder
package exists.

`--dry-run` may read bounded public metadata, but it writes no persistent
consumer cache, tool lock or manifest and does not preflight the package graph.
A normal registry add verifies the package files and prepares the selected
graph, commits the tool lock, then activates the import and command in
`project.json`. Prepared package files or cache may remain if a later step fails;
the new command remains inactive until manifest activation commits. If the lock
commit succeeds but parent-directory sync fails, the command returns nonzero
with a `COMMITTED` durability warning and stops before manifest activation: a
new command is inactive, while an identical registration that was already
active remains active. Do not describe this multi-file operation as
all-or-nothing.

For local development against an already registered package command,
`lykn plugin link NAME PROVIDER_PROJECT` selects a source project whose package
identity and selected export match the registration; an unrelated local plugin
is not a substitute. `lykn plugin link` then uses the local source selection;
`lykn plugin unlink NAME` returns to the package registration. Together, all
repeated `--runtime-arg=ARG` values supplied to one `link` command form the
complete replacement permission vector for that local selection; they do not
add to the committed vector, and the last flag does not replace the earlier
supplied values. Supplying only a read grant therefore also removes any prior
env grant, so provide the complete policy the local command needs. Link does
not build or run the provider, and neither link nor unlink changes the
committed package pin or tool lock. The version-pinned
[CLI guide](https://github.com/lykn-lang/lykn/blob/08a20a1aa6da782d01c17244377a4d8a60f3e698/docs/guides/15-lykn-cli.md)
and [plugin examples](https://github.com/lykn-lang/lykn/tree/08a20a1aa6da782d01c17244377a4d8a60f3e698/examples/plugins)
are earlier v1/manual references. They do not describe the local v2 source
metadata shown in this chapter; use them for package and manual-override
background only.

The security boundary is worth keeping in view: a provider is trusted code.
Runtime grants constrain its invocation, not the provider build. Plugin
discovery stays explicit; core names remain protected; errors and numeric
statuses remain observable. Under `buildPolicy: "existing"`, existing output
is checked but is not proven fresh against source edits; rebuild it explicitly.
Deno 2.9.6 also has an observed limitation with comma-containing scoped
permission paths ([deno#37114](https://github.com/denoland/deno/issues/37114)).
Keep grants narrow and do not work around that limitation by granting a wider
directory.

## Native npm addons with `lykn add`

Lykn authors write ESM-oriented source and run it with Deno. A dependency can
still use Node-API compatibility and load a native library. This example uses
Turso 0.8.4 with a local database. It needs no hosted account or service.

Create a disposable project and enter it.

```sh
lykn new native-demo
cd native-demo
```

In the owning `project.json`, set the top-level `"nodeModulesDir": "auto"`
property alongside the existing fields. Keep the workspace and imports.
A native addon may need this local layout. Run the add from the project.

```sh
lykn add npm:@tursodatabase/database@0.8.4
mkdir -p packages/native-example
```

Inspect the bare and slash entries in `project.json` and the resulting
`deno.lock` and `node_modules`. Add prepares the raw owner configuration.
If preparation fails after the import is written, correct the cause and retry.
There is no need to create a symlink or run an npm executable.

A source-checkout scaffold can also create a nonempty `project.local.json`
for the local testing package. Inspect it before running. For this disposable
example, if the scaffold generated that testing overlay and you want to follow
the raw-config commands, save its bytes outside the project and remove only
that generated file. Ordinary projects may have no overlay. Keep any existing
development overrides you need and use the effective-config path described
below instead.

Save the following complete program as `mod.lykn` in the `native-example`
directory under `packages`.
The fixed row makes the result easy to check. The separate verify mode only
opens an existing database and queries it.

```lisp
;; Embedded Turso persistence smoke test. Run from the project root.
(import "@tursodatabase/database" (connect))

(func assert-person
  :args (:array rows)
  :returns :boolean
  :body
  (if (not (= rows:length 1))
    (throw (new Error
      (template "Expected exactly one saved person; got " rows:length))))
  (bind person (get rows 0))
  (if (not (and (= person:id 1)
                (= person:name "Sofie")
                (= person:answer 42)))
    (throw (new Error
      (template "Unexpected saved person: " (JSON:stringify person)))))
  true)

(async
  (func query-person
    :args (:object db)
    :returns :array
    :body (await (db:all "SELECT id, name, answer FROM lykn_smoke ORDER BY id"))))

(async (func create-and-query
  :args (:string path)
  :returns :boolean
  :body
  (bind db (await (connect path)))
  (try
    (await (db:exec
      "CREATE TABLE IF NOT EXISTS lykn_smoke (id INTEGER PRIMARY KEY, name TEXT NOT NULL, answer INTEGER NOT NULL)"))
    ;; Parameters carry values; the SQL contains no interpolated user data.
    (await (db:run
      "INSERT INTO lykn_smoke (id, name, answer) VALUES (?, ?, ?) ON CONFLICT (id) DO UPDATE SET name = excluded.name, answer = excluded.answer"
      1 "Sofie" 42))
    (bind rows (await (query-person db)))
    (assert-person rows)
    (console:log "PASS create, insert and query:" rows)
    true
    (finally (await (db:close))))))

(async (func reopen-and-query
  :args (:string path)
  :returns :boolean
  :body
  ;; A verifier must neither create a missing database nor write seed data.
  (bind db (await (connect path (obj :readonly true :fileMustExist true))))
  (try
    (bind rows (await (query-person db)))
    (assert-person rows)
    (console:log "PASS reopen existing database read-only:" rows)
    true
    (finally (await (db:close))))))

(bind mode (?? (get Deno:args 0) "smoke"))
(bind path (?? (get Deno:args 1) "target/turso-smoke.db"))
(if (not (or (= mode "smoke") (= mode "verify")))
  (throw (new Error "Usage: mod.lykn [smoke|verify] [database-path]")))

(console:log "Runtime:" Deno:version)
(console:log "Database:" path)
(if (= mode "smoke")
  (await (create-and-query path)))
(await (reopen-and-query path))
(console:log "PASS" mode)
```

On the measured macOS ARM64 setup, inspect the selected file from the project
root. On another platform, inspect the package's optional dependencies, loader
branch and actual installed file before choosing a grant.

```sh
file ./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node
```

For a raw configuration on that setup, run the example with the exact native
file. The three environment permissions let the loader read those names.
Leave the variables unset for the ordinary run.

```sh
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write \
  --allow-read=./node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- smoke target/native01.db
```

The program prints the saved row and reopens it read-only. Verify in a fresh
process with the lock frozen. An absent database should fail without creating
one.

```sh
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write \
  --allow-read=./node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- verify target/native01.db
```

### Local overlays and native trust

With no nonempty local imports overlay, `lykn run` passes the raw
`project.json` to Deno. With an overlay, Lykn writes
`target/lykn/project.effective.json`, rebases relative imports and drops the
workspace field. Deno can prepare a separate `target/lykn/node_modules` and
`target/lykn/deno.lock` beside that config. The add still edits and prepares
the raw owner. Inspect both configurations and locks. Use the actual selected
file in the effective tree and scope read access to its loader root. On the
measured setup the corresponding run is

```sh
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write \
  --allow-read=./target/lykn/node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./target/lykn/node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- smoke target/overlay01.db
```

Use the same effective scopes with `--frozen` and `verify` for a fresh
read-only check. A grant for the raw file does not cover the effective file.

A missing import mapping fails during module resolution. A missing selected
binary can produce `MODULE_NOT_FOUND`; a denied environment read names the
variable, and a present file without FFI permission produces a permission
cause. Inspect the loader's cause chain when it reports a generic optional
dependency error. Avoid following its generic npm-install suggestion or
setting loader bypass variables.

Trusting a native library admits code with the process's operating-system
privileges. Deno's read/write scopes do not sandbox subsequent native system
calls. The example can create its local database with `--deny-write` because
the library performs that I/O. The verifier explicitly uses the library's
`readonly` and `fileMustExist` options. Keep database sidecars, including WAL
files, with the database while inspecting it. This example establishes the
measured local setup, with a warm cache, and makes no portability or production
backup guarantee.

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
