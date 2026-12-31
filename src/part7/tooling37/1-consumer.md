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

