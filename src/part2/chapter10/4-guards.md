## Guards: `:when` Clauses

A guard adds a condition to a pattern. If the pattern matches but the guard is
false, that clause does not run and matching continues with the next clause.
The imported `@lykn/consl` package is local source; see [its local package
resolution instructions](https://github.com/lykn-lang/lykn/blob/7fb021a320762b9cfc7059081071ae29d6b7d015/lib/consl/README.md#local-package-resolution).

Here, the first `Soup` clause matches the selected lunch, but its guard is
false. The next `Soup` clause handles that same value:

```lisp
(import "@lykn/consl" consl)

(type Lunch
  (Soup :string flavour)
  Salad)

(bind :Lunch selected-lunch (Soup "tomato"))
(match selected-lunch
  ((Soup flavour) :when (= flavour "mushroom") (consl:log "mushroom soup"))
  ((Soup flavour) (consl:log (template "fallback for " flavour)))
  (Salad (consl:log "salad")))
```

It logs `fallback for tomato`.

The pattern matched in both `Soup` clauses, but only the second clause ran.
Guards make a clause conditional: matching its pattern is not enough to prove
that the clause can handle every value of that shape. This is why the first
clause does not make the later fallback unreachable.

Matching a row binds the values it reads before evaluating that row's guard.
If the guard changes a field and returns false, matching continues in source
order. A later row reads the subject again, so it sees the changed field. A
captured number is still the number that was bound before the guard ran.

```lisp,run
(type (Option T) (Some :T value) None)
(bind (:Option :number) original (Option:Some 7))

(console:log
  (match original
    ((Option:Some captured)
      :when (do (console:log "guard" captured)
                (Reflect:set original "value" "changed")
                false)
      "guarded row")
    ((Option:Some later) (template "after " later))
    (Option:None "none")))
```

The first row logs its captured `7`, writes the field, and declines the value.
The next row matches the still-`Some` object and reads its current field:

```text
guard 7
after changed
```

The source object is mutable even though its binding is immutable. A guard's
effects are not rolled back on failure. With a frozen `Option` object, the
write cannot change the field, so the later row would read `7`. Do not infer a
concrete payload type for that later read from the stale pre-guard value.

Guards also do not contribute to exhaustiveness. This fully defined match is
rejected because its only `Filled` clause can fail its guard:

```lisp
(type Filling
  (Filled :number amount)
  Empty)

(bind selected-filling (Filled 5))
(match selected-filling
  ((Filled amount) :when (> amount 0) amount)
  (Empty 0))
```

`lykn check` and `lykn compile` both report:

> error: non-exhaustive match: missing '(Filled _)'

Add an unguarded clause for `Filled` (or a wildcard `_`) to cover the values
the guard may reject.

An unguarded clause can make a later clause unreachable. This example defines
both variants, so it is exhaustive. The second `Apple` row has a guard, but an
earlier unguarded row already covers every `Apple`, so the guarded row is
genuinely unreachable:

```lisp
(import "@lykn/consl" consl)

(type Fruit
  (Apple :string variety)
  Banana)

(bind selected-fruit (Apple "gala"))
(match selected-fruit
  ((Apple variety) (consl:log "first" variety))
  ((Apple variety) :when (= variety "gala")
    (consl:log "guarded duplicate" variety))
  (Banana (consl:log "banana")))
```

At compile time `lykn compile` reports `10:3: warning: unreachable match
clause` on the guarded `Apple` row. At runtime it logs `first gala`.

The first unguarded clause handles the value before matching can reach the
guarded row. Guards refine when a matching clause runs, but they do not replace
coverage or make a genuinely subsumed clause reachable.
