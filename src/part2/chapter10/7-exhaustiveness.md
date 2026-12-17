## Exhaustiveness: A Bounded Safety Check

The native compiler reports a missing case when it can prove that a match
subject comes from a fresh local fielded constructor and can resolve that
constructor to its complete local ADT family. In that case, every possible
case in the owner family must be covered by unguarded rows, or the source must
include an explicit fallback.

For example, this binding initializer leaves out `Empty`:

```text
(type Shape (Filled :number amount) Empty)
(bind amount (match (Shape:Filled 7) ((Shape:Filled value) value)))
```

The native `lykn check` and `lykn compile` commands reject it with a
`non-exhaustive match: missing 'Empty'` diagnostic. `compile
--strip-assertions` rejects the same source for the same reason: coverage is a
semantic check and does not disappear when runtime assertions are stripped.

### What the closed-family proof establishes

The subject supplies the owner evidence. Arm names alone do not: a foreign,
shadowed, imported, or arbitrary object does not become a proven local ADT
subject just because its arms mention familiar constructors. An immutable
alias of a declared namespace preserves that owner's identity when a case is
qualified. That does not make a subject stored in a value alias a blanket
closed-family proof. The new proof requires a fresh fielded-constructor
subject; a bare zero-field value such as `Shape:Empty` is outside that subject
route, although `Shape:Empty` remains a sibling case when a fresh
`Shape:Filled` subject is checked. The proof is deliberately limited to cases
the native compiler can identify and inspect safely.

**Guards make clauses partial.** A guarded row does not count toward coverage,
even when its guard is the literal `true`. The checker treats guarded rows
conservatively rather than evaluating guards for the coverage matrix, so keep
an unguarded row or a fallback for that case.

When every row is guarded, none contributes to the matrix:

```text
(type Shape (Filled :number amount) Empty)
(bind amount
  (match (Shape:Filled 7)
    ((Shape:Filled value) :when true value)
    (Shape:Empty :when true 0)))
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
  :body (match response (Signal:Red "red") (Signal:Green "green")))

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

**Nested patterns do not imply a recursive family proof.** If a local
`Result:Ok` field is declared as an `Option`, then
`(Result:Ok (Option:Some value))` checks the outer Result owner and the inner
Option owner. That pattern does not by itself establish all possible nested
payload combinations. Include a fallback when those combinations are not
handled explicitly; visible case names alone do not identify either owner.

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
