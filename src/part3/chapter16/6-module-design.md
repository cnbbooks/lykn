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

### Match through a renamed import

Suppose another module calls the same type `Reply`. Save this forwarding
module as `replies.lykn` beside `outcome.lykn`.

```lisp
(import "./outcome.js" ((alias Outcome Reply)))
(exports Reply)
```

Now save this as `display.lykn`. We can choose a local name again.
First try `lykn check display.lykn` on its own. Expect an unknown owner
error for `answer`. The compiler can see the import but cannot tell which
cases belong to it until we supply the graph below.

```lisp,compile-fail
(import "./replies.js" ((alias Reply answer)))

(func count-items :args (:answer reply) :returns :number :body
  (match reply
    ((answer:Accepted count) count)
    (answer:Rejected 0)))

(console:log (count-items (answer:Accepted 3))
             (count-items answer:Rejected))
```

Who declared `answer:Accepted`? Follow `answer` to `Reply`, then to
`Outcome`. All three names lead to one declaration. Its owner token
travels with the export. A second copy of the same file loaded at a
different URL creates a different owner, even with identical source.

For this experiment we supply the compiler with the route explicitly.
Save the following as `replies.json`. Each module has an ID for this
build. The import records the exact text from the source. Both exports
refer to the original definition, with different JavaScript names.

```json
{
  "schema": "lykn.type-interfaces", "version": 1,
  "runtimeAbi": "lykn.adt.v1", "currentModuleId": "replies",
  "modules": [
    {
      "moduleId": "outcome", "imports": [],
      "typeDefinitions": [{
        "ownerRef": {"moduleId": "outcome", "declarationId": "Outcome"},
        "name": "Outcome", "visibility": "public",
        "cases": [
          {"name": "Accepted", "fields": [
            {"name": "count", "type": {"kind": "builtin", "keyword": "number"}}
          ]},
          {"name": "Rejected", "fields": []}
        ]
      }],
      "exports": [{
        "name": "Outcome",
        "ownerRef": {"moduleId": "outcome", "declarationId": "Outcome"},
        "namespaceExport": "Outcome",
        "ownerTokenExport": "__lykn_adt_v1_owner_Outcome",
        "caseExports": {
          "Accepted": "__lykn_adt_v1_case_Outcome_Accepted",
          "Rejected": "__lykn_adt_v1_case_Outcome_Rejected"
        }
      }]
    },
    {
      "moduleId": "replies",
      "imports": [{"specifier": "./outcome.js", "targetModuleId": "outcome"}],
      "typeDefinitions": [],
      "exports": [{
        "name": "Reply",
        "ownerRef": {"moduleId": "outcome", "declarationId": "Outcome"},
        "namespaceExport": "Reply",
        "ownerTokenExport": "__lykn_adt_v1_owner_Reply",
        "caseExports": {
          "Accepted": "__lykn_adt_v1_case_Reply_Accepted",
          "Rejected": "__lykn_adt_v1_case_Reply_Rejected"
        }
      }]
    }
  ]
}
```

Copy it to `display.json`, change `currentModuleId` to `"display"`
and append this third record to the `modules` array.

```json
{
  "moduleId": "display",
  "imports": [{"specifier": "./replies.js", "targetModuleId": "replies"}],
  "typeDefinitions": [], "exports": []
}
```

Build in dependency order. The compiler checks the local source and
compares each dependency's compiled output without running it.

```sh
lykn compile outcome.lykn -o outcome.js
lykn compile replies.lykn --type-interfaces replies.json -o replies.js
lykn check display.lykn --type-interfaces display.json
lykn compile display.lykn --type-interfaces display.json -o display.js
deno run --no-config display.js
```

Expect `3 0`. Try changing `answer:Rejected` to `answer:Unknown` in the
pattern and repeat the check. The compiler knows which cases belong to
this owner. It still needs separate evidence about what an arbitrary
imported function returns. The explicit v1 route covers ordinary ADTs
with no type parameters.

### One receipt, two names

A billing module calls a receipt a bill. If it forwards the original
type, can a caller pass a string receipt wherever a string bill is
expected? Yes. The compiler follows both names to the same definition
and checks the type argument too.

Try this in a fresh directory. This example uses the experimental
source-backed module compiler. Save the definition in `receipt.lykn`.
First try ordinary standalone compilation. Expect it to reject the
generic export. We'll build it with the producer option below.

```lisp,compile-fail
(type (Receipt T)
  (Issued :T value)
  Pending)

(exports (type Receipt))
```

In `billing.lykn`, forward the original binding under a new name.

```lisp
(import "./receipt.js" ((alias Receipt Bill)))
(exports Bill)
```

Save the consumer as `display.lykn`. The assignment to `invoice` is
the interesting line. There is no conversion. Standalone compilation
fails here too. Without the producer inputs the compiler cannot tell
whether `Bill` and `Receipt` share a definition.

```lisp,compile-fail
(import "./receipt.js" (Receipt))
(import "./billing.js" (Bill))

(bind (:Receipt :string) paid (Receipt:Issued "paid"))
(bind (:Bill :string) invoice paid)
(bind message
  (match invoice
    ((Bill:Issued text) text)
    (Bill:Pending "pending")))

(console:log message)
```

The two producers need a build description. Save this as `modules.json`.
The first entry asks Lykn to freeze the outer case. The second module
only forwards a binding. Its own default profile cannot change the
case created by `Receipt`.

```json
{
  "modules": [
    {
      "source": "receipt.lykn",
      "output": "receipt.js",
      "profile": { "kind": "frozen-outer", "owner": "Receipt" },
      "assertions": "checked"
    },
    {
      "source": "billing.lykn",
      "output": "billing.js",
      "profile": { "kind": "mutable" },
      "assertions": "checked"
    }
  ]
}
```

Stage each dependency before its consumer. Lykn rebuilds the relevant
sources in memory and compares the installed JavaScript and declarations
without executing the dependency code. The last command runs the example.

```sh
lykn compile receipt.lykn --producer-modules modules.json -o receipt.js
lykn compile billing.lykn --producer-modules modules.json -o billing.js
lykn check display.lykn --resolved-modules modules.json
lykn compile display.lykn --resolved-modules modules.json -o display.js
deno run --no-config display.js
```

Expect `paid`. Now change just the second annotation to
`(:Bill :number)` and repeat the check. A string receipt cannot become
a numeric bill. The compiler catches the mismatch even when you compile
with `--strip-assertions`. At runtime both applications share the same
owner token, so a case test alone could never recover that distinction.

A second copy of `receipt.js` loaded at a different URL defines a
different owner, even if every byte matches. If you want two names for
one type, forward the binding. Keep the direct producer to type
declarations and explicit type exports, and the forwarding module to
named imports and exports. Values returned by an arbitrary imported
function need separate evidence. The next helper lesson shows how the
resolved-module route establishes it for a restricted source body.

### A second installation

Try building the same source at a second URL. Append this entry to
the `modules` array in `modules.json`.

```json
{
  "source": "receipt.lykn",
  "output": "other.js",
  "profile": { "kind": "frozen-outer", "owner": "Receipt" },
  "assertions": "checked"
}
```

Save this as `other-display.lykn`. The type arguments agree. Will
the last binding still work?

```lisp,compile-fail
(import "./billing.js" (Bill))
(import "./other.js" ((alias Receipt Other)))

(bind (:Other :string) paid (Other:Issued "paid"))
(bind (:Bill :string) invoice paid)
```

```sh
lykn compile receipt.lykn --producer-modules modules.json -o other.js
lykn check other-display.lykn --resolved-modules modules.json
```

Expect the check to reject the assignment. Follow the imports back
to their definitions. `Bill` still comes from `receipt.js`, while
`Other` comes from `other.js`. Renaming the import cannot make those
two installations share a type.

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

### A verified helper

The [previous receipt definition](#one-receipt-two-names) gives us
`Receipt<T>` with an issued case and a pending case. Can a helper choose
between them while the caller still matches the result exhaustively? The
resolved-module route checks the helper's source and the arguments at each
call. Save the existing definition as `receipt.lykn`, then save the four
files below under the names shown.

In `helper.lykn` the boolean selects a constructor. Both exits must
produce the declared application, even when one branch appears unlikely.
Standalone compilation fails because the imported owner needs the manifest.

```lisp,compile-fail
(import "./receipt.js" (Receipt))

(func (issue T)
  :args (:boolean ready :T value)
  :returns (:Receipt :T)
  :body (if ready (Receipt:Issued value) Receipt:Pending))

(exports issue)
```

In `shop.lykn`, forward the callable under a new name.

```lisp
(import "./helper.js" ((alias issue sell)))
(exports sell)
```

In `counter.lykn`, call the forwarded helper with two different type
arguments and match both results. Standalone checking needs the manifest
to resolve the owner in the patterns.

```lisp,compile-fail
(import "./receipt.js" (Receipt))
(import "./shop.js" (sell))

(bind paid (sell true "paid"))
(bind waiting (sell false 42))

(bind message
  (match paid
    ((Receipt:Issued text) text)
    (Receipt:Pending "pending")))

(bind total
  (match waiting
    ((Receipt:Issued amount) amount)
    (Receipt:Pending 0)))

(console:log message total)
```

Save the producer description as `helpers.json`.

```json
{
  "modules": [
    {
      "source": "receipt.lykn",
      "output": "receipt.js",
      "profile": { "kind": "frozen-outer", "owner": "Receipt" },
      "assertions": "checked"
    },
    {
      "source": "helper.lykn",
      "output": "helper.js",
      "profile": { "kind": "mutable" },
      "assertions": "checked"
    },
    {
      "source": "shop.lykn",
      "output": "shop.js",
      "profile": { "kind": "mutable" },
      "assertions": "checked"
    }
  ]
}
```

Standalone compilation of the helper lacks the imported owner evidence.
The manifest lets Lykn rebuild the dependency chain and check the actual
source-backed products. Stage in dependency order, then check and run the
consumer in the same directory.

```sh
lykn compile receipt.lykn --producer-modules helpers.json -o receipt.js
lykn compile helper.lykn --producer-modules helpers.json -o helper.js
lykn compile shop.lykn --producer-modules helpers.json -o shop.js
lykn check counter.lykn --resolved-modules helpers.json
lykn compile counter.lykn --resolved-modules helpers.json -o counter.js
deno run --no-config counter.js
```

Expect `paid 0`. The first call returns an issued string receipt and the
second returns a pending numeric receipt. Remove the first pending arm and
check again. The match needs both cases. The forwarding name preserves the
original callable and owner identities. Each call checks its own arguments.

An ordinary foreign function can advertise a similar return type in a
declaration. That declaration supplies no source proof of the returned
owner or its type argument. For unknown values, keep a fallback and validate
the fields you use. See the [interop example](../chapter14/4-interop-spectrum.html)
for a runnable boundary check.

#### Rebuild the dependency chain

Try appending a blank line to the generated `receipt.d.ts` in this
exercise and repeat the check of `counter.lykn`. The compiler reports
a stale producer. It compares the installed files with the products it
expects from the manifest. Run the three producer commands again in
order, then recheck and rebuild the counter. A static import still
counts if the importing module never calls the function it names.

If a JavaScript host reports `use @lykn/lang/modules or
@lykn/browser/modules for v2`, it needs the module compiler entry.
Here v2 names the **type interface format**. The producer separately
chooses whether fields are writable. Changing a version number in a
file cannot make the installed JavaScript match a different contract.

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
