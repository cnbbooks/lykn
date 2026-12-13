## The `lykn` CLI

The current command surface:

```text
lykn language toolchain

Commands:
  fmt      Format .lykn files
  check    Check .lykn syntax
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
provider and may build it. This small distinction lets the catalogue remain
useful even when a tool is not ready to run.

The consumer owns the command name, registration and runtime permission flags;
the provider kind determines where the command comes from:

| Provider kind | What the registration selects | What invocation does |
|---|---|---|
| `executable` | An explicit absolute program path or path relative to the consumer project root, plus optional configured prefix arguments. | Runs that program directly. Lykn neither searches `PATH` nor builds provider source. If the program is a runtime such as Deno, put its flags in the configured arguments; Lykn adds no implicit grants. |
| `lykn-project` | A distinct local project, an exact workspace package and one of its public export keys, such as `./cli`. | Builds the provider workspace with the actual Lykn host, then runs the selected built entry with the provider's configuration and lock. The consumer supplies `runtimeArgs`; the runtime working directory is the consumer root. |
| `package` | A dependency key in the consumer root `project.json` imports, pinned to one exact JSR package version, plus one public export key. | After `lykn plugin prepare` verifies and prepares the package cache and generated tool lock, runs the selected compiled entry. It does not build provider source. |

For a `lykn-project` provider, its `project.json`, package metadata, lock,
build and local import configuration remain provider-owned. The consumer does
not need to build its own workspace first.

On invocation Lykn builds the selected provider with the actual Lykn host, then
runs its selected output with the provider's configuration and the consumer's
project root as the working directory. The command tail reaches the child as
separate native arguments, including empty strings, spaces and Unicode. The
child inherits stdin, stdout and stderr, and its numeric exit status is
returned. Lykn sets `LYKN` to the executable in use and provides
`LYKN_PLUGIN_CONTEXT` with exactly five fields: `version`, `command`,
`projectRoot`, `invocationCwd`, and `lyknExecutable`.

`runtimeArgs` belongs to the consumer. Lykn adds no implicit Deno grants, and
runtime permissions do not sandbox the trusted provider build. A failed build
or missing public source export does not fall back to stale compiled output.
Providers are foreground children, not arbitrary process-tree supervisors;
Lykn makes no promise to clean up every descendant a provider might start.

### Make an ordinary provider

The bundled generator is a convenient way to obtain the reference source. Start
with an empty consumer inside a disposable directory that can hold both
projects, and generate exactly one provider:

```sh
mkdir -p plugin-work/consumer
cd plugin-work/consumer
lykn plugin create test-plugin --path ..
cd ../test-plugin
lykn build
lykn test
lykn dist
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
Metadata-only bounds and normalization rules are documented in the
[CLI guide](https://github.com/lykn-lang/lykn/blob/08a20a1aa6da782d01c17244377a4d8a60f3e698/docs/guides/15-lykn-cli.md).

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
lykn run --no-prompt \
  --allow-read=target/lykn/build/test-plugin/templates \
  packages/test-plugin/cli.lykn test-command Ada
```

### Give the consumer the switch

The generated provider initially reads only its greeting asset. Build it before
running its tests, and stage the distribution while still in the provider
project:

```sh
lykn build
lykn test
lykn dist
```

Now return to the empty sibling consumer and register the ordinary local
command. No hand-written consumer JSON is needed:

```sh
cd ../consumer
lykn plugin add ../test-plugin
lykn plugin list
lykn --help
lykn test-plugin test-command Ada
```

The greeting prints `test-plugin: Hello, Ada!`. The generated registration
stores `buildPolicy: "existing"`: invocation uses the output from the explicit
provider build, without building the provider implicitly.

Suppose the next version also wants to adjust its greeting using an environment
variable. Add an environment capability to the source command declaration,
then read that variable in `cli.lykn`:

```json
"capabilities": [
  {"kind": "env", "name": "GREETING_STYLE"}
]
```

```lisp
(bind style (Deno:env:get "GREETING_STYLE"))
(bind greeting-prefix
  (if (= style "Good morning,") "Good morning," prefix))
```

Rebuild the provider, return to the same consumer, and try the old alias again:

```sh
cd ../test-plugin
lykn build
cd ../consumer
GREETING_STYLE='Good morning,' lykn test-plugin test-command Ada
```

That invocation fails with Deno's environment permission error. The old
registration predates the new request, so rebuilding provider code does not
silently widen the consumer's runtime policy. A new alias without explicit
consent is refused too, even if a runtime flag is offered as additional policy:

```sh
lykn plugin add ../test-plugin --as styled-plugin --dry-run
lykn plugin add ../test-plugin --as styled-plugin \
  --runtime-arg=--allow-env=GREETING_STYLE --dry-run
```

The preview names the missing consent `--grant=env=GREETING_STYLE`. Acknowledge
that exact request and install the evolved command:

```sh
lykn plugin add ../test-plugin --as styled-plugin --grant=env=GREETING_STYLE
GREETING_STYLE='Good morning,' lykn styled-plugin test-command Ada
```

This prints exactly `test-plugin: Good morning, Ada!`. The grant is the
consumer's explicit acknowledgment; Deno still enforces the runtime permission
when the child reads the variable.

The installer owns changes to the consumer's `project.json`. Inspect its static
catalogue, then exercise the alias, exact argument tail, and child help:

```sh
lykn plugin list
lykn --help
lykn styled-plugin test-command Ada
lykn styled-plugin inspect "" "two words" "λ"
lykn styled-plugin --help
```

The provider's own `--help` is a child invocation, unlike `lykn --help` and
`lykn plugin list`, which read registration metadata without running the
provider.

The `inspect` output shows the argument tail as separate values, including an
empty string, a value with spaces, and Unicode. Its context keeps
`projectRoot` at the consumer and records the invoking directory separately.
The consumer owns the alias, registration, and runtime grant vector; the
provider owns its source capabilities and build. The consumer's
`lykn.plugins.lock.json` is for prepared registry packages, so this local
provider workflow does not create a package lock.

An unknown tail command follows the same public route and returns status `2`.
Removing the asset-read grant makes the greeting fail with a permission error;
the right repair is to grant that one asset directory, not to widen access.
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
only makes sense once that matching lock and cache have been prepared. Never
invent the tool lock or a claim that a placeholder package exists.

For local development against an already registered package command,
`lykn plugin link NAME PROVIDER_PROJECT` selects a matching source project;
`lykn plugin unlink NAME` returns to the package registration. Together, all
repeated `--runtime-arg=ARG` values supplied to one `link` command form the
complete replacement permission vector for that local selection; they do not
add to the committed vector, and the last flag does not replace the earlier
supplied values. Supplying only a read grant therefore also removes any prior
env grant, so provide the complete policy the local command needs. Link does
not build or run the provider, and neither link nor unlink changes the
committed package pin or tool lock. The maintained
[CLI guide](https://github.com/lykn-lang/lykn/blob/08a20a1aa6da782d01c17244377a4d8a60f3e698/docs/guides/15-lykn-cli.md)
and [plugin examples](https://github.com/lykn-lang/lykn/tree/08a20a1aa6da782d01c17244377a4d8a60f3e698/examples/plugins)
cover the package and local-override details.

The security boundary is worth keeping in view: a provider is trusted code.
Runtime grants constrain its invocation, not the provider build. Plugin
discovery stays explicit; core names remain protected; errors and numeric
statuses remain observable; and no failed build quietly runs yesterday's
output. Deno 2.9.6 also has an observed limitation with comma-containing scoped
permission paths ([deno#37114](https://github.com/denoland/deno/issues/37114)).
Keep grants narrow and do not work around that limitation by granting a wider
directory.
