## Exhaustiveness: A Bounded Safety Check

The native compiler reports a missing case when it can prove that a match
subject comes from a local fielded constructor and can resolve that constructor
to all cases in its complete local ADT family. The proof follows supported
immutable local bindings, including a simple `bind`, sequential grouped
`bind`, scoped `let`, and transitive value aliases. In every case, the match
must cover the whole owner family with unguarded rows or include an explicit
fallback.

An alias preserves the value's local origin. It does not narrow the value to
the case seen in its initializer. For example, a match on `named` still needs
both `Delivery` cases even if `named` refers to a `Shipped` delivery. The
compiler follows that local name back to the constructor. It does not infer
the subject from a variable name or guess from the constructors in the arms.

The native CLI checks supported aliases for missing family cases. The current
JavaScript compiler API, `lykn(source)`, does not perform this static alias
coverage check. It can emit the match and retain its defensive runtime throw,
so a value from an omitted case can still fail at runtime. Use native
`lykn check` to catch the missing case before running the program.

This native-only diagnostic specimen leaves out `Collected`:

```text
(type Delivery
  (Collected :string parcel-code)
  (Shipped :string parcel-code))

(bind parcel-code "PKG-2048"
      original (Delivery:Collected parcel-code)
      named original)
(bind label
  (match named
    ((Delivery:Shipped code) code)))
```

The native `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions` commands all reject the incomplete alias
with `non-exhaustive match: missing '(Collected _)'`. Assertion stripping does
not disable this semantic check. Add the omitted arm to make the source valid.
This complete version can be run as written:

```lisp
(import "@lykn/consl" consl)

(type Delivery
  (Collected :string parcel-code)
  (Shipped :string parcel-code))

(bind parcel-code "PKG-2048"
      original (Delivery:Collected parcel-code)
      named original)
(consl:log
  (match named
    ((Delivery:Collected code) (template "Collected: " code))
    ((Delivery:Shipped code) (template "Shipped: " code))))
```

It logs `Collected: PKG-2048`, naming both the selected case and its payload.

The rule applies when the match initializes a binding, appears inside a call,
or supplies a function result. The Book's complete example in Section 10.6
tests all three positions. In a function, the local proof starts from values
constructed and named within that function. It does not extend through a
deferred capture.

### What the closed-family proof establishes

The compiler follows a value alias through its resolved local immutable
binding. A namespace alias is different: it names the constructor namespace
and does not by itself show where a match subject came from. A foreign,
shadowed, imported, mutable, captured, escaped, or arbitrary value is not
proved to be a local ADT value just because its arms mention familiar
constructors. The native compiler follows only local flows it can identify
and inspect safely. A qualified zero-field value does not establish an origin
for this proof. A zero-field case still counts as a sibling in a proved
fielded constructor's family. Mixed-origin joins also fall outside this proof.

**Guards make clauses partial.** A guarded row does not count toward coverage,
even when its guard is the literal `true`. The checker treats guarded rows
conservatively rather than evaluating guards for the coverage matrix, so keep
an unguarded row or a fallback for that case.

When every row is guarded, none contributes to the matrix:

```text
(type Shape (Filled :number amount) Empty)
(bind amount
  (match (Filled 7)
    ((Filled value) :when true value)
    (Empty :when true 0)))
```

The native CLI rejects this source with both `Filled` and `Empty` missing; a
literal-true guard is still partial under this conservative rule.

**A direct `:any` formal needs a source fallback.** The compiler requires a
fallback when a match's whole subject is an ordinary explicit `:any` parameter,
as in `(match response ...)`. A nested function that refers to that same
parameter also qualifies. Here, ordinary means the parameter has no default,
rest marker, or destructuring. Raw-call formals and aliases are outside this
rule. The compiler accepts an unguarded wildcard or binding. Constructor-
looking rows do not prove that callers always pass those constructors. The
following source is rejected.

```text
(type Signal Red Green)
(func describe :args (:any response) :returns :string
  :body (match response (Red "red") (Green "green")))

non-exhaustive match: an explicit :any subject requires an unguarded fallback
suggestion: add an unguarded wildcard `_` or binding clause
```

The same source is rejected by `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions`. The strip flag does not disable this
semantic check.

A guarded wildcard or binding stays partial, even when its guard is literally
`true`. This source is still rejected.

```text
(func match-guard :args (:any response) :returns :any
  :body (match response
    ((obj :code code) code)
    (rest :when true "guarded")))

non-exhaustive match: an explicit :any subject requires an unguarded fallback
```

An unguarded binding catches `null` as well as other values. The following
module logs `null` and then `7`.

```lisp
(import "@lykn/consl" consl)

(func echo :args (:any value) :returns :any
  :body (match value (other other)))

(consl:log (echo null))
(consl:log (echo 7))
```

This rule checks for a source catchall. It does not infer a domain from arm
patterns using the closed-family coverage algorithm. Boolean literal arms
remain comparisons. This rule does not promise a `true`/`false` domain. Other
annotations, nested payloads and subjects whose origin is not proved by this
narrow route remain outside it.

**Nested patterns do not imply a recursive family proof.** A pattern such as
`(Ok (Some value))` tests nested tags, but it does not by itself establish all
possible nested payload combinations. Include a fallback when those
combinations are not handled explicitly.

### The Escape Hatch

When partial handling is intentional, say what should happen for the remaining
values. This fragment belongs inside an existing handler:

```text
(match status
  (200 (process-ok))
  (404 (not-found))
  (_ (do (throw (new Error "status handler: unexpected status")))))
```

The emitter also keeps a defensive runtime throw for values that reach no
clause. An explicit fallback makes that behavior visible and reviewable in the
source.

### The Algorithm

Lykn's native match checker uses Maranget's pattern usefulness machinery for
the proved local owner family and retains the existing root-match checks for
subjects outside that proof. The same pattern-analysis implementation also
serves multi-clause `func` overlap checking. These consumers share an engine;
they do not make arbitrary values or nested payloads into closed domains.

### Why It Matters

When the compiler has enough evidence to name a closed local family, a missing
case can be reported at its match site instead of waiting for an unexpected
value at runtime. For inputs whose domain is open or not proven, an explicit
fallback remains the clearest way to make the intended behavior visible.
