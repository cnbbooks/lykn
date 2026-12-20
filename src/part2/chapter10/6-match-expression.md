## `match` Is an Expression

`match` can produce a value in demonstrated binding, call-argument, and
function-body positions. This complete example exercises all three and logs
the results through the optional console package:

```lisp
(import "@lykn/consl" consl)

(type Shape (Filled :number amount) Empty)

(bind amount
  (match (Filled 7)
    ((Filled value) value)
    (Empty 0)))

(bind total
  (+ 10
    (match (Filled amount)
      ((Filled value) value)
      (Empty 0))))

(func selected :args () :returns :number
  :body (match (Filled total)
          ((Filled value) value)
          (Empty 0)))

(consl:log amount)
(consl:log total)
(consl:log (selected))
```

It logs `7`, then `17`, then `17`.

The first match is a value bound to `amount`; the second is nested as an
argument to `+`; the last match is the function's tail expression and supplies
its return value.

The same function position still needs its missing sibling. The following
source is rejected by the native `lykn check` and both ordinary and stripped
`lykn compile` commands:

```text
(type Shape (Filled :number amount) Empty)
(func selected :args () :returns :number
  :body (match (Filled 7)
          ((Filled value) value)))
```

Each command reports `non-exhaustive match: missing 'Empty'`. The compiler
does not infer a complete family from the lone `(Filled value)` arm.

The repository setup and pinned separate-consumer steps are given with the
first console example in Section 10.3.

### How It Works

When `match` appears in value position, the compiler wraps its branches in an
immediately invoked function expression (IIFE). Each selected clause returns
its value, and the IIFE produces the result of the match.

### Three Contexts, Three Strategies

The compiler chooses code generation based on the surrounding expression and
the checks it must preserve:

- **Statement position**: a branch chain, without an IIFE.
- **Value position**: an IIFE whose branches return values.
- **Function-body position**: a match supplies the body result. Depending on
  return-type and contract checks, the emitter may stage that result before
  returning it; a direct branch `return` is not guaranteed.

Write the source expression normally; these are emitter choices. Coverage is a
separate analysis question. The native closed-family check applies when the
compiler can prove a fresh local fielded constructor subject and its declared
owner family. For aliases, host objects, or other subjects outside that proof,
include an explicit fallback rather than assuming the same closed-domain
analysis.

### A match inside a local `let`

Surface `let` keeps related names inside one computation. Its bindings run in
order, so a later initializer can use an earlier one. A `match` in the body
selects the qualified constructor and binds that case's payload.

```lisp
(import "@lykn/consl" consl)

(type Delivery
  (Collected :string parcel-code)
  (Shipped :string parcel-code))

(let (parcel-code "PKG-2048"
      delivery (Delivery:Shipped parcel-code))
  (consl:log
    (match delivery
      ((Delivery:Collected code) (template "Collected: " code))
      ((Delivery:Shipped code) (template "Shipped: " code)))))
```

It logs `Shipped: PKG-2048`. The second binding uses the first to construct a
`Shipped` delivery. The match selects that case and gives its payload the local
name `code`. Change only the initializer to
`(Delivery:Collected parcel-code)`. The output becomes `Collected: PKG-2048`,
with the same parcel code.

Both cases are listed, so this locally constructed example needs no fallback.
The current native closed-family check recognizes a fresh fielded constructor
as the match subject. It does not yet follow a name introduced by `let`. Keep
an explicit fallback when a let-bound subject can contain a value outside the
cases you handle.

### Why This Matters

JavaScript has no built-in expression-level multi-way dispatch. `match` lets a
program select a value across several branches without manually assigning a
temporary in an `if`/`else` chain.
