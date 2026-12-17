## `match` Is an Expression

`match` can produce a value in demonstrated binding, call-argument, and
function-body positions. This complete example exercises all three and logs
the results through the optional console package:

```lisp
(import "@lykn/consl" consl)

(type Shape (Filled :number amount) Empty)

(bind amount
  (match (Shape:Filled 7)
    ((Shape:Filled value) value)
    (Shape:Empty 0)))

(bind total
  (+ 10
    (match (Shape:Filled amount)
      ((Shape:Filled value) value)
      (Shape:Empty 0))))

(func selected :args () :returns :number
  :body (match (Shape:Filled total)
          ((Shape:Filled value) value)
          (Shape:Empty 0)))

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
  :body (match (Shape:Filled 7)
          ((Shape:Filled value) value)))
```

Each command reports `non-exhaustive match: missing 'Empty'`. The fresh
`Shape:Filled` subject establishes the local owner; its qualified arm leaves
the zero-field sibling uncovered.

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

### Why This Matters

JavaScript has no built-in expression-level multi-way dispatch. `match` lets a
program select a value across several branches without manually assigning a
temporary in an `if`/`else` chain.
