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

Use `lykn lint` and `lykn fmt` for Lykn source. Generated JavaScript is compiler-owned. Use external JavaScript tools such as `deno lint` for separately maintained JavaScript.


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

