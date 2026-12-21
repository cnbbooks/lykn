## Module Design

Brief guidance on structuring Lykn modules.

### One Module, One Concern

A module should do one thing well. A `math-utils.lykn` that also handles string formatting is two modules wearing one filename.

### Export Types and Functions, Not State

If a module exports a `cell`, you've created shared mutable state across module boundaries — exactly what Chapter 13 warned against. Export functions that *manage* state internally; don't export the state itself.

```lisp
;; Good: state is internal, interface is functional
(bind db (cell #a()))

(export (func add-record
  :args (:object record)
  :body (swap! db (fn (:array items) (conj items record)))))

(export (func get-records
  :returns :array
  :body (express db)))
```

### Prefer Named Exports

Named exports enable tree-shaking and make imports self-documenting. Default exports are for modules that genuinely have one primary thing — a component, a main function, a configuration object.

### Export an ADT by its owner

When the cases form one public type, export the type declaration explicitly.
Save this producer as `outcome.lykn`.

```lisp
(type Outcome
  (Accepted :number count)
  Rejected)

(exports (type Outcome))
```

The type request publishes the `Outcome` namespace and its cases. Call the
fielded case as `Outcome:Accepted` in Lykn. The zero-field case is a value,
`Outcome:Rejected`. A JavaScript or TypeScript module reads those same values
as `Outcome.Accepted(3)` and `Outcome.Rejected`. Each case carries the identity of this `Outcome` declaration. An object
literal with matching data is still a structural value.

Exporting the `Outcome` namespace makes its constructors available to a
consumer. It does not, by itself, give a consumer's match a local constructor
origin for the closed-family check. That check follows qualified values the
compiler can resolve from the current source, as described in
[Chapter 10.7](../../part2/chapter10/7-exhaustiveness.html). Treat an outcome
received from another module or caller as open at that boundary and include a
fallback unless the value is reconstructed locally under that rule.

Compile the producer, then save the consumer beside it as `consumer.ts`.

```sh
lykn compile outcome.lykn -o outcome.js
deno check consumer.ts
```

```ts
// @deno-types="./outcome.d.ts"
import { Outcome } from "./outcome.js";

const reply: Outcome = Outcome.Accepted(3);
if (reply.tag === "Accepted") {
  reply.count += 1;
}
console.log(reply.tag, Outcome.Rejected.tag); // Accepted Rejected
```

For this direct-file check, the `@deno-types` hint tells Deno to read the
compiler's adjacent declaration for `outcome.js`. An installed package
consumer resolves its shipped declaration through the package metadata
without this hint. The declaration lets `Outcome` name both the TypeScript
union and the runtime namespace. The case tag is readonly. The numeric `count` payload is writable. A case from another owner remains a different type
even if its tag and payload look identical.

Legacy modules using `(exports Accepted Rejected)` still export individual
case bindings. Inline `(export (type ...))` remains a compatibility form. Use
the explicit request for a new producer whose public API is the whole ADT.
Lykn resolves the type request against the declaration in the same module.

### A frozen case crosses a module boundary

The same `outcome.lykn` can be built with the private frozen-outer
producer trial. Choose a new output directory for the pair:

```sh
mkdir -p target/f1-export-trial
lykn compile outcome.lykn --adt-producer-profile frozen-outer-v2 \
  --adt-producer-owner Outcome --adt-producer-out-dir target/f1-export-trial/producer
```

The trial writes `mod.js` and its `mod.d.ts` together in the new
directory. It also writes a private package manifest that points to both.
Use the emitted pair when checking a consumer. This example is
self-contained. If your producer imports other modules, those imports
must also resolve from the emitted module's location.

```ts
// @deno-types="./target/f1-export-trial/producer/mod.d.ts"
import { Outcome } from "./target/f1-export-trial/producer/mod.js";

const before = Outcome.Accepted(3);
const after = Outcome.Accepted(before.count + 1);

console.log(before.count, after.count, before === after);
```

Save this as `frozen-consumer.ts` beside `outcome.lykn`. Run
`deno check frozen-consumer.ts` and then `deno run frozen-consumer.ts`.
It prints `3 4 false`. The old case still holds 3, and the constructor
produced a second case with 4.

Try adding `before.count = 4`. The TypeScript checker reports that
`count` is readonly. A plain JavaScript caller can read the same field.
Its attempt to replace the field fails at runtime: for example,
`Reflect.set(before, "count", 4)` returns `false`. A field that holds
an object still shares that object with other references, as the
[reading experiment](../chapter14/4-interop-spectrum.html#try-a-frozen-outer-reading)
shows.

The trial's generated owner and case exports have a v2 prefix. Ordinary
producers use the v1 names. Application code can keep importing the
`Outcome` namespace. A forwarding module can rename that binding and
still expose the same constructor and singleton. Loading an independent
copy evaluates a new owner. The trial is a local JavaScript and
TypeScript package exercise. Lykn's trusted imported-owner analysis
uses its own evidence rules.

### Keep Import Lists Explicit

Even though it's more typing, `(import "./utils.js" (add subtract multiply))` tells you exactly what a module depends on. Lykn enforces this by banning namespace imports. The explicitness isn't a cost — it's the documentation.

### Local aliases belong to a package

For a helper used only inside one workspace member, put its mapping in
that member's `deno.json`. For example, a member can declare
`"imports": {"helper": "./answer.lykn"}`. Save this as `answer.lykn`
beside that config.

```lisp
(bind answer 42)
(exports answer)
```

Its `mod.lykn` can import the binding explicitly.

```lisp
(import "helper" (answer))
(if (not (= answer 42)) (throw (new Error "Expected 42")))
```

When you stage the workspace, the member's generated config maps
`helper` to `./answer.js`. A root mapping is appropriate for an edge
between members. See [Portable workspace staging](../../part6/chapter31/5-deployment.html)
for a complete layout and relocation commands.

### Module names and package paths

`(exports answer)` makes a binding available from a module. A package's
`deno.json` separately chooses which module paths callers can import by
package name. For example, a package can declare

```json
{"name":"@example/answers","version":"1.0.0",
 "exports":{".":"./entry.lykn","./helper":"./nested/helper.lyk"}}
```

Here `@example/answers` selects the entry and `@example/answers/helper`
selects the helper. A private module can still be imported relatively inside
the package. Its JavaScript can travel with the package while the package's
public paths prevent consumers from importing it by package subpath.
`lykn dist` maps the declared source paths to their JavaScript outputs.
See [Deployment patterns](../../part6/chapter31/5-deployment.html) under
Local package payloads for a complete producer and consumer.

### Keep macro entry points explicit

A macro module can export selected definitions with `(export (macro ...))`.
Other local or imported macros remain private when the module explicitly
exports macros. A consumer selects names with `import-macros` and can
rename each with `alias`. Runtime `exports`, ADT type requests and package
paths describe separate interfaces. See the
[two-file macro lesson](../../part7/chapter33/3-macros.html) for the
compile-time interface in use.
