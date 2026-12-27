## `match` Is an Expression

`match` can produce a value in binding, call-argument, and function-body
positions. The first two matches use one immutable `Delivery` value through
successive names. The function constructs another delivery inside its body so
its match starts from local evidence:

```lisp
(import "@lykn/consl" consl)

(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)))

(bind parcel-code "PKG-2048"
      original (Delivery:Shipped parcel-code)
      named original)

(bind label
  (match named
    ((Delivery:Collected code) (template "Collected: " code))
    ((Delivery:Shipped code) (template "Shipped: " code))))

(func describe :args () :returns :string
  :body
    (let (local-code "PKG-2048"
          local-delivery (Delivery:Shipped local-code)
          local-alias local-delivery)
      (match local-alias
        ((Delivery:Collected code) (template "Collected: " code))
        ((Delivery:Shipped code) (template "Shipped: " code)))))

(consl:log label)
(consl:log (match named
  ((Delivery:Collected code) (template "Collected: " code))
  ((Delivery:Shipped code) (template "Shipped: " code))))
(consl:log (describe))
```

It logs `Shipped: PKG-2048` three times.

The first match initializes `label`. The second is the argument to
`consl:log`. The function's `let` constructs and names its own delivery, then
the match supplies the function result. No captured value is needed to
establish that subject.

The full declared family is required even when the initializer selects only
one case. This diagnostic specimen handles `Shipped` but
omits `Collected`:

```lisp,compile-fail
(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)))

(bind parcel-code "PKG-2048"
      original (Delivery:Shipped parcel-code)
      named original)
(bind label
  (match named
    ((Delivery:Shipped code) (template "Shipped: " code))))
```

Even though this parcel selects `Shipped`, the match still needs the
`Collected` arm because `Delivery` declares both cases. If you add a third way
to receive a parcel, do you want the compiler to point you back to this match?
Native `lykn check`, `lykn compile`, and `lykn compile --strip-assertions`
report `non-exhaustive match: missing '(Collected _)'`. Add that arm to make
the match valid. Strict JavaScript `lykn(source)` rejects the same source with
`non-exhaustive match: missing '(Delivery:Collected _)'`. The docs compile-fail
fence checks rejection; it does not compare the diagnostic text.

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
separate analysis question. The closed-family check follows a resolved
local ADT value through supported immutable local bindings, including
sequential grouped `bind`, scoped `let`, and value aliases. The source can be a
fielded constructor call or a qualified zero-field case value. It checks the
constructor's whole declared family, even when the initializer selects one
case. Host objects and subjects whose local origin cannot be proved remain
outside that closed-family proof, so include an explicit fallback when those
values may reach the match.

Conditional expressions can produce match subjects too. The example in
[Chapter 6's section on choosing between cases of one family](../chapter6/5-conditional.html)
joins a three-operand `?`, nested `if`, and `cond`. Every branch can return a
different `Delivery` case, including its zero-field `Waiting` value, while the
match still checks the whole family.

### A match inside a local `let`

Surface `let` keeps related names inside one computation. Its bindings run in
order, so a later initializer can use an earlier one. A `match` in the body
selects the qualified constructor and binds that case's payload.

```lisp
(import "@lykn/consl" consl)

(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)))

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
The native check follows this local `let` binding to its fielded constructor
and verifies the complete `Delivery` family. Section 10.7 shows how the same
proof starts from a qualified zero-field value. A fallback is still useful when a
subject can arrive through a route outside the proof or when the match is
intentionally partial.

### Why This Matters

JavaScript has no built-in expression-level multi-way dispatch. `match` lets a
program select a value across several branches without manually assigning a
temporary in an `if`/`else` chain.
