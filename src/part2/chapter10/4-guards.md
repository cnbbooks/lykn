## Guards: `:when` Clauses

A clause guard adds a condition to a pattern. Lykn first matches the pattern
and binds its variables, then evaluates the expression after `:when`. If the
guard is false, matching continues with the next clause.

Here the first pattern selects an envelope containing a soup. Its guard
can use the `flavour` bound by the inner pattern.

```lisp
(type Lunch
  (Soup :string flavour)
  Salad)
(type Order (Packed :Lunch lunch))

(bind selection (Order:Packed (Lunch:Soup "tomato")))
(match selection
  ((Order:Packed (Lunch:Soup flavour)) :when (= flavour "mushroom")
    (console:log "mushroom soup"))
  ((Order:Packed (Lunch:Soup flavour))
    (console:log "soup" flavour))
  (_ (console:log "another lunch")))
```
```text
soup tomato
```

Both patterns select the tomato soup. The first guard tests for mushroom, so
the second clause handles the order. Each attempted clause matches the
original subject independently. If a payload property has a getter, a later
clause can read it again.

The native compiler leaves guarded clauses out of its exhaustiveness check.
This match can fall through when its only `Filling:Filled` clause fails the
guard.

```lisp
(type Filling
  (Filled :number amount)
  Empty)

(match (Filling:Filled 5)
  ((Filling:Filled amount) :when false amount)
  (Filling:Empty 0))
```

`lykn check` and `lykn compile` report missing coverage for the filled case.
Add an unguarded `Filling:Filled` clause or a wildcard `_` to cover the
values the guard may reject.

An unguarded clause can make a later clause unreachable. This match covers both
cases in the `Fruit` family. The first clause already handles every
`Fruit:Apple`, so the second clause can never reach its guard.

```lisp
(type Fruit
  (Apple :string variety)
  Banana)

(match (Fruit:Apple "gala")
  ((Fruit:Apple variety) (console:log "first" variety))
  ((Fruit:Apple variety) :when true
    (console:log "guarded duplicate" variety))
  (Fruit:Banana (console:log "banana")))
```
```text
first gala
```

`lykn compile` reports `warning: unreachable match clause` on the guarded
`Fruit:Apple` row. For exhaustive coverage, provide a clause that can
handle each case without depending on a guard.
