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
both fields when checking a local payload. See [Local package payloads](../../part6/chapter31/5-deployment.html)
for a dependency-free consumer exercise. This local check does not establish
registry publication or npm packing behavior.
Each `files` entry must be a clean UTF-8 relative path. Paths containing
`* ? [ ] { } !` are rejected.

Declaration generation is enabled by default. When a current Lykn module
exports an ADT with `(exports (type Outcome))`, the compiler emits
`outcome.js` and its matching `outcome.d.ts`. `lykn dist`
stages that pair for a declared package entry or subpath, and the generated
literal `files` list includes both files. A JavaScript consumer loads the
same `Outcome` namespace shown in the Module Design example. TypeScript
loads the adjacent declaration and can use `Outcome` as both a type and a
runtime value. This applies separately to the root entry and each declared
subpath. Genuine JavaScript-only files keep their inference stubs.

Put both producers in `packages/outcomes` inside a Lykn workspace. Declare
the public source paths in `packages/outcomes/deno.json`.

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

For example, expose the Outcome producer from the Module Design lesson at
the package root and save this second producer as `audit.lykn`.

```lisp
(type Audit
  :constructors
  ((Recorded :string message)))

(exports (type Audit))
```

After `lykn build` and `lykn dist`, a consumer can import the root and subpath.

```ts
import { Outcome } from "@example/outcomes";
import { Audit } from "@example/outcomes/audit";

const reply: Outcome = Outcome.Accepted(3);
const event: Audit = Audit.Recorded("saved");
console.log(reply.tag, event.tag);
```

The generated package manifests map these specifiers to the declared root
and subpath JavaScript outputs. The adjacent `.d.ts` files supply their types.
Each explicit type export resolves the local declaration in its source
module.

For an ordinary whole workspace, the generated root `project.json` carries
runtime defaults from the raw root config. External npm, JSR and HTTP(S)
targets retain their spelling. Registered local targets are mapped to their
owned staged outputs, and legacy rewritten prefix imports receive matching
root aliases. Development overlays, tasks and permissions stay outside this
contract. See [Portable workspace staging](../../part6/chapter31/5-deployment.html)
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

