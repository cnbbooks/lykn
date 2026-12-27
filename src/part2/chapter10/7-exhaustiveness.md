## Exhaustiveness: A Bounded Safety Check

The native compiler and strict JavaScript `lykn(source)` report missing cases
when they prove that a match subject comes from a local qualified ADT value
and resolve its owner to the complete declared family. The value can come from a
fielded constructor call or from a zero-field case written as a value. The
proof follows supported immutable local bindings, including a simple `bind`,
sequential grouped `bind`, scoped `let`, and transitive value aliases. For a
proved applied subject, it can also follow an authenticated constructor field
into its declared nested family. In every case, the match must cover the whole
family at each proved level with unguarded rows or include an explicit
fallback.

An alias preserves the value's local origin. It does not narrow the value to
the case seen in its initializer. For example, a match on `named` still needs
both `Delivery` cases even if `named` refers to a `Shipped` delivery. The
compiler follows that local name back to the constructor. It does not infer
the subject from a variable name or guess from the constructors in the arms.

Both compiler routes check supported aliases for missing family cases. Their
diagnostics name the same missing case, though the JavaScript API includes the
qualified owner in its message. Use native `lykn check` for the native CLI
diagnostic before running the program.

This diagnostic specimen leaves out `Collected`:

```lisp,compile-fail
(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)))

(bind parcel-code "PKG-2048"
      original (Delivery:Collected parcel-code)
      named original)
(bind label
  (match named
    ((Delivery:Shipped code) code)))
```

Native `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions` reject with
`non-exhaustive match: missing '(Collected _)'`. Strict JavaScript
`lykn(source)` rejects with
`non-exhaustive match: missing '(Delivery:Collected _)'`.
Assertion stripping does not disable this semantic check. Add the omitted arm
to make the source valid.
This complete version can be run as written:

```lisp,run
(import "@lykn/consl" consl)

(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)))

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
and does not by itself show where a match subject came from. A
constructor freezes the outer case. A field containing a reference
can still lead to an ordinary object whose contents change.

For a proved applied subject, nested constructor rows can also cover
the declared cases of a field's applied family. The nested proof
follows the resolved owner and type arguments. A familiar case
spelling or a raw tag cannot establish that proof.
Passing the object through an opaque call or return, storing it in a mutable
cell, or reading it back from a cell does not preserve a closed-family proof.
Nor does a copy made with `assoc` or a JavaScript spread establish that a
value came from a qualified constructor. A built-in type annotation can check
a value's JavaScript type; it does not identify which ADT constructor made an
object. Use an explicit fallback for values that may arrive by one of those
open routes.

A qualified constructor call creates a new value with a new local origin. Its
field is checked when the constructor runs in checked output, and a later
match can prove the whole declared family from that fresh constructor. This
does not repair the older object or any aliases to it. A join of values from
different owners or with an unknown alternative does not establish one owner.
Separately constructed values from the same owner can still establish that
owner when every normal branch comes from that local family, as in Chapter 6's
choice example.

Here a mutable cell now holds the zero-field case. The match handles both
declared cases and includes a fallback for any value the cell may provide:

```lisp,run
(import "@lykn/consl" consl)

(type Reading
  :constructors
  ((Value :number amount)
   Missing))

(bind store (cell (Reading:Value 23)))
(reset! store Reading:Missing)
(bind current (express store))
(consl:log
  (match current
    ((Reading:Value amount) (template "value " amount))
    (Reading:Missing "empty")
    (_ "not a Reading")))
```

```text
empty
```

It logs `empty`. `express` reads what the cell holds now; it does not create a
new qualified constructor value. The fallback makes the handling explicit for
values whose origin the match checker cannot prove.

A device can change the object it gave you. To keep a reading for
later, inspect the current amount and construct a case containing
the number you observed. Here a device replaces its amount with a
string, so we use the last known amount of 41.

```lisp,run
(import "@lykn/consl" consl)

(type Reading
  :constructors
  ((Value :number amount)
   Missing))

(func overwrite :args (:any data) :body
  (set! data:amount "changed"))

(bind device (obj :amount 23))
(overwrite device)
(bind amount device:amount)
(bind observed (if (= (typeof amount) "number") amount 41))
(bind fresh (Reading:Value observed))
(consl:log
  (match fresh
    ((Reading:Value value) value)
    (Reading:Missing 0)))
```

```text
41
```

The `typeof` check inspects the value once. The constructor makes a
new `Reading` with a fixed numeric field. The compiler can now check
the match against the complete family.

If you remove the `Reading:Missing` row from the last match, native
`lykn check` reports `non-exhaustive match: missing 'Missing'`. Strict
JavaScript `lykn(source)` reports
`non-exhaustive match: missing '(Reading:Missing)'`.
The fresh constructor establishes the `Reading` family, so a match on `fresh`
must cover both `Value` and `Missing`. The specimen below omits `Missing` and
fails that requirement:

```lisp,compile-fail
(type Reading :constructors ((Value :number amount) Missing))
(bind fresh (Reading:Value 41))
(match fresh
  ((Reading:Value amount) amount))
```

**A qualified singleton keeps its owner.** A qualified zero-field case is a
frozen value that can establish the subject's origin, including through
immutable local aliases. A namespace alias names the type family; it does not
by itself tell the compiler where a subject came from. The owner is part of
the identity, so `Reading:Missing` and `Record:Missing` are distinct values
even though both cases end in `Missing`. A copied object with the same visible
fields and an unqualified legacy value do not establish the same qualified
origin.

This complete match follows a named singleton through the local bindings. The
fielded sibling is still required, even though `reading` is known to be the
zero-field case:

```lisp
(import "@lykn/consl" consl)

(type Reading
  :constructors
  ((Value :number amount)
   Missing))
(type Record
  :constructors
  ((Value :string id)
   Missing))

(bind family Reading
      none family:Missing
      reading none
      record-end Record:Missing)

(consl:log
  (match reading
    (Reading:Missing "no reading")
    ((Reading:Value amount) (template "reading " amount))))
(consl:log
  (match record-end
    (Record:Missing "no record")
    ((Record:Value id) (template "record " id))))
(consl:log
  (Object:is-frozen family)
  (Object:is-frozen none)
  (Object:is none Reading:Missing)
  (Object:is none Record:Missing))
```

It logs `no reading`, `no record`, then `true true true false`. `family` names
the `Reading` namespace. `none` names its frozen singleton, and `reading` is a
second immutable alias for that same value. The last comparison is false
because the other owner's `Missing` value has a different identity. Each match
lists its own owner's complete family. The matches come before the identity
checks because calls that receive a value can let it escape the local proof.

This diagnostic omits the fielded sibling even though `reading`
is the singleton. The compiler still requires the full `Reading` family:

```lisp,compile-fail
(type Reading :constructors ((Value :number amount) Missing))
(bind family Reading
      none family:Missing
      reading none)
(bind label
  (match reading
    (Reading:Missing "no reading")))
```

Native `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions` report
`non-exhaustive match: missing '(Value _)'`. Strict JavaScript `lykn(source)`
reports `non-exhaustive match: missing '(Reading:Value _)'`. Stripping runtime
assertions does not turn off this static family check.

This diagnostic pairs a `Record` subject with a same-spelled
`Reading` case. The compiler rejects the owner mismatch; a wildcard fallback
does not make a pattern from another family belong to `Record`:

```lisp,compile-fail
(type Reading :constructors ((Value :number amount) Missing))
(type Record :constructors ((Value :string id) Missing))
(bind record-end Record:Missing)
(match record-end
  (Reading:Missing "not a Reading")
  (_ "fallback"))
```

Native `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions` report
`constructor 'Missing' belongs to a different type; expected a constructor from 'Record'`.
Strict JavaScript `lykn(source)` reports
`constructor 'Missing' belongs to a different type; expected a constructor from 'Record'`.
A wildcard does not suppress the owner mismatch in either route.

### Conditional results keep the family

When every possible normal result of `?`, `if`, or `cond` belongs to the same
local owner, a later match keeps that owner's closed-family proof. Branches can
return different cases, but the condition does not narrow the match to whichever
case a particular test will choose. The checker considers each source branch,
even if its test is a literal. Chapter 6's runnable example shows the `?`,
nested `if`, and `cond` forms together.

A branch that returns another owner's value, a host object, or an ordinary
open input prevents the join from proving one owner. Include a fallback for
values from those paths. A call that receives the joined value before the
match can also let that value escape. Keep the match before such a call, or
write a fallback for the still-open result. A call in a branch that cannot
reach the match does not affect the normal path. An explicit `throw` has no
normal result, so it does not introduce another owner; the remaining
returning branch still requires every case in its family.

Here the choice can also return `Record:Missing` or `null`. The `Delivery`
row handles its own singleton, and the wildcard handles values outside that
family:

```lisp
(import "@lykn/consl" consl)

(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)
   Waiting))
(type Record
  :constructors
  ((Archived :string id)
   Missing))

(bind use-record true
      use-open false
      selected
        (if use-record
          Record:Missing
          (if use-open null Delivery:Waiting)))

(consl:log
  (match selected
    (Delivery:Waiting "waiting for a parcel")
    (_ "outside Delivery")))
```

It logs `outside Delivery`. The selected owner is not a single local family,
so the fallback remains part of the source.

This diagnostic uses an expression-position `if` with two
possible `Delivery` results. The match handles only `Shipped`, so it omits
both `Collected` and the `Waiting` singleton:

```lisp,compile-fail
(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)
   Waiting))
(bind selected
  (if true
    (Delivery:Shipped "PKG-2048")
    Delivery:Waiting))
(bind label
  (match selected
    ((Delivery:Shipped code) (template "Shipped: " code))))
```

Native `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions` report both `Collected` and `Waiting` as
missing. Strict JavaScript `lykn(source)` reports
`non-exhaustive match: missing '(Delivery:Collected _)', '(Delivery:Waiting)'`.
Even with the literal `true` test, both source branches contribute to the
choice.

This expression-position diagnostic has one returning branch and one branch
that throws. The thrown path cannot reach the later match, but the match still
needs the complete `Delivery` family:

```lisp,compile-fail
(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)
   Waiting))
(func describe :args (:boolean ship-now) :returns :string :body
  (bind selected
    (if ship-now
      (Delivery:Shipped "PKG-2048")
      (throw (new Error "shipment stopped"))))
  (bind label
    (match selected
      ((Delivery:Shipped code) code)))
  label)
```

Native `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions` report the omitted `Collected` and `Waiting`
cases. Strict JavaScript `lykn(source)` reports
`non-exhaustive match: missing '(Delivery:Collected _)', '(Delivery:Waiting)'`.
The throwing path does not add another normal result, but the surviving
`Shipped` path still requires the complete family.

**Guards make clauses partial.** A guarded row does not count toward coverage,
even when its guard is the literal `true`. The checker treats guarded rows
conservatively rather than evaluating guards for the coverage matrix, so keep
an unguarded row or a fallback for that case.

When every row is guarded, none contributes to the matrix:

```text
(type Shape :constructors ((Filled :number amount) Empty))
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
(type Signal :constructors (Red Green))
(func describe :args (:any response) :returns :string
  :body (match response (Signal:Red "red") (Signal:Green "green")))

non-exhaustive match: an explicit :any subject requires an unguarded fallback
suggestion: add an unguarded wildcard `_` or binding clause
```

The same source is rejected by `lykn check`, `lykn compile`, and
`lykn compile --strip-assertions`. The strip flag does not disable this
semantic check. Strict JavaScript `lykn(source)` accepts this direct `:any`
formal, so keep this separate from the qualified local-family rule above.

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

### Follow the result through a helper

Direct construction of `(:Receipt :string)` can establish the owner
and payload type. A verified imported call can establish the same facts
when the source-backed module route checks the helper's exits and the
actual arguments. The caller can then cover both `Receipt:Issued` and
`Receipt:Pending`, with a string payload in the issued arm.

A foreign declaration can describe a similar result. Its return annotation
alone supplies no proof of the owner or type argument. Keep an explicit
fallback for unknown values and validate the fields before using them.
The [module lesson](../../part3/chapter16/6-module-design.html#a-verified-helper) stages the
verified call and shows how to remove an arm to observe the diagnostic.

Try a value whose fields look familiar.

```lisp,run
(type (Receipt T) :constructors ((Issued :T value) Pending))

(let (response (JSON:parse "{\"tag\":\"Issued\",\"value\":42}"))
  (console:log
    (match response
      ((Receipt:Issued _) "issued")
      (Receipt:Pending "pending")
      (_ "foreign"))))
```

This prints `foreign`. Parsing JSON gives you the fields in the text.
Only a constructor can supply the missing `Receipt` identity.
Delete the last arm and check again. Even with both variants listed,
the match needs an unguarded fallback because the compiler cannot
establish that the subject belongs to this generic family. A guard
on the last arm could fail too.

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
