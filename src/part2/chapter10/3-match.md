## `match`: Structural Pattern Matching

`match` evaluates a subject and tries its clauses in order. A pattern can
compare a literal, test a constructor tag, or bind a value for the clause body.
For example, a local algebraic data type can describe a value that is either
filled with an amount or empty:

```lisp
(import "@lykn/consl" consl)

(type Shape (Filled :number amount) Empty)

(match (Filled 7)
  ((Filled amount) (consl:log "filled" amount))
  (Empty (consl:log "empty")))
```

Output:

> filled 7

The subject here is a fresh call to the local, fielded constructor `Filled`.
The native compiler can connect that producer to `Shape` and check the complete
local case family. The unguarded `(Filled amount)` arm covers the payload case;
`Empty` is a zero-field constructor and is written without a payload. Coverage
comes from the subject's established owner and its declared cases, not merely
from names that happen to appear in the arms.

For a generic local type, a proved application can also give each selected
field its concrete type inside that arm. See [Match an applied result
locally](8-option-result.html#match-an-applied-result-locally) for the shipping
desk's zero reading, missing measurement, and failed read.

In this repository, `project.json` maps `@lykn/consl` to the generated package
under `target/lykn/build/consl/`; run `lykn build` before running the module.
For a separate consumer, follow the pinned [local package resolution
instructions](https://github.com/lykn-lang/lykn/blob/e4d431b7612c785ee624df5e69434d41926de7db/lib/consl/README.md#local-package-resolution)
to stage the package with `lykn dist`, copy it locally, and add the consumer's
import mapping.

### Structural object patterns

An object pattern can select ordinary properties from a plain data object, such
as an object parsed from JSON. A clause can be written as
`((obj :ok true :data data) data)`, followed by `(_ "error")` as a fallback.

This is a structural test on an object. A host `Response` from `fetch` or a DOM
`Event` may expose inherited properties or accessors, so it is not the same
kind of value as a plain data object. Use the host API deliberately and keep a
fallback for inputs whose shape is not known.

### Literal patterns and open values

Literal patterns compare values, and `_` matches anything without binding it.
For example, `(match status (200 "ok") (404 "not found") (_ "unknown"))`.
Numbers, strings, and values from an open host boundary have no finite set of
cases for the compiler to enumerate. Include an explicit fallback when those
are possible subjects.

`true` and `false` are literal patterns too. Their spelling does not grant a
general finite-domain coverage proof; use `_` when the subject's domain is not
otherwise established.

### Nested patterns

Patterns may be nested, for example `(Ok (Some value))`. That syntax tests both
constructor levels at runtime. It does not by itself prove that the compiler
has an exhaustive description of every nested payload family. When the nested
value can vary, include an explicit fallback for cases you do not handle.

### The wildcard `_`

Use `_` for all remaining cases.

Even a match accepted by static analysis keeps a defensive runtime failure if
no clause matches. A fallback arm makes the behavior for an unexpected value
visible in the source instead of relying on that final throw.

### No pattern-matching runtime

The compiler emits ordinary tag/property checks and branches. There is no
pattern-matching runtime library or dispatch table; the generated JavaScript is
an implementation detail of the source program.
