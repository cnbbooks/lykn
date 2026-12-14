## Shadowing

An inner `bind` or surface `let` can use the same name as an outer binding. The inner one *shadows* the outer one — within its scope, the inner binding wins. With `let`, the initializer runs before the local name exists, so this example's initializer reads the outer `x`:

```lisp
(import "@lykn/consl" consl)
(bind x 10)

(func double-it
  :args (:number x)        ;; shadows outer x
  :returns :number
  :body (* x 2))           ;; refers to the parameter, not outer x

(consl:log-lines #a(
  (double-it 5)
  x
  (let (x (+ x 1)) x)
  x))
```

### When Shadowing Is a Problem

Shadowing is sometimes intentional — a function parameter naturally has the same name as something in the outer scope. But it's often accidental: you meant to use the outer `x` and didn't notice that the inner scope had its own.

Legal shadowing is ordinary lexical behavior, but can make code harder to read. The Lykn analyzer emits a warning (not an error) for shadowed bindings. Warnings appear during compilation and don't prevent output, but they signal that you should double-check your intention. Existing name validation still rejects reserved or otherwise prohibited identifiers.

### The `_` Convention

Names prefixed with `_` are exempt from unused-binding warnings — this is the standard convention for values you need to destructure but don't intend to use. Shadowing warnings still apply to `_`-prefixed names, though, because shadowing is about *ambiguity*, not about whether the binding is used.
