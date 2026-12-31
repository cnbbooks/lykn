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
may need registry access. See [Running Tests](../../part6/chapter29/7-running-tests.html)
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

