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
Save this producer as `outcome.lykn`:

```lisp
(type Outcome
  (Accepted :number count)
  Rejected)

(exports (type Outcome))
```

The type request publishes the `Outcome` namespace and its cases. Call the
fielded case as `Outcome:Accepted` in Lykn. The zero-field case is a value,
`Outcome:Rejected`. A JavaScript or TypeScript module reads those same values
as `Outcome.Accepted(3)` and `Outcome.Rejected`. The generated case values
belong to this `Outcome` declaration, so a plain object with the same `tag`
and fields does not have the same nominal identity.

Compile the producer, then save this consumer beside it as `consumer.ts`:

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
union and the runtime namespace. The case tag is readonly; the `count`
payload can be updated. A case from another owner remains a different type
even if its tag and payload look identical.

This explicit owner export is distinct from the legacy flat form
`(exports Accepted Rejected)`, which exports individual case bindings. Inline
`(export (type ...))` remains a compatibility form. Use the explicit request
for a new producer whose public API is the whole ADT. The local type request
describes this module's declaration. It does not make imported Lykn types
available to another module's Lykn compiler pass.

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
