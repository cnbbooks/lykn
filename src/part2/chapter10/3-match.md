## `match`: Pattern Matching

`match` evaluates its subject once and tries its clauses in order. A pattern can
compare a literal, select a case of an algebraic data type, inspect object
properties, or bind a value for the clause body.

### Qualified case patterns

Use the type namespace and the case name to say which family you mean.
`(Reading:Count value)` takes a `Count` from the `Reading` family and binds
its payload as `value`. Write a zero-field case such as `Reading:Missing`
on its own. Its pattern binds no payload.

```lisp
(type Reading Missing (Count :number value))

(match (Reading:Count 7)
  ((Reading:Count value) (console:log "count" value))
  (Reading:Missing (console:log "missing")))
```
```text
count 7
```

The subject is a direct call to a local constructor. The native compiler can
establish that it belongs to `Reading` and check that the two unguarded arms
cover that family. Every qualified pattern names a declared case. A fielded
pattern must provide a subpattern for each field in declaration order.

A qualified pattern checks the family as well as the case. Two namespaces can
use the same case name, and a JavaScript object can have the same properties.
Those possibilities matter when you match an input from outside your code.

An immutable alias keeps the same family. After `(bind reading Reading)`,
`(reading:Count value)` matches the same case. Each attempted qualified
pattern reads its namespace binding before it checks the subject. Initialise
an alias before calling code that matches through it.

```lisp
(type Reading Missing (Count :number value))
(type Inventory (Count :number value))

(func describe :args (:any input) :returns :string
  :body
  (match input
    ((Reading:Count value) (template "reading " value))
    (Reading:Missing "missing")
    (_ "unrecognised input")))

(console:log (describe (Reading:Count 7)))
(console:log (describe Reading:Missing))
(console:log (describe (Inventory:Count 4)))
(console:log (describe (obj :tag "Count" :value 7)))
```
```text
reading 7
missing
unrecognised input
unrecognised input
```

The first two inputs come from `Reading`. The inventory value and the plain
object both reach the wildcard. In a match with qualified root patterns, keep
those roots in the same family. Choose a wildcard for the other possible
values of an open subject.

To handle just one case, use the same pattern in `if-let` or `when-let`.
For example, `(if-let ((Reading:Count value) input) value 0)` returns the
count from a matching reading and returns zero otherwise.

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

Suppose a local `Envelope` declares a case `Wrapped` whose payload has type
`Reading`. The pattern `(Envelope:Wrapped (Reading:Count value))` selects the
outer case, reads its payload, then tests the inner family and case before
binding `value`. Use `Reading` for the inner qualified pattern because the
field declaration identifies that family. Keep a fallback when there are
nested combinations you do not handle.

### The wildcard `_`

Use `_` for all remaining cases.

Even a match accepted by static analysis keeps a defensive runtime failure if
no clause matches. A fallback arm makes the behavior for an unexpected value
visible in the source instead of relying on that final throw.

### No pattern-matching runtime

The compiler emits ordinary branches and property checks, including the family
identity check for a qualified case. That check still runs in a build with
stripped assertions. No pattern-matching library is needed.
