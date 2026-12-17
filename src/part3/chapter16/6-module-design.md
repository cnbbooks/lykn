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
