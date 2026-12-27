## The Conditional Expression

JavaScript's ternary operator (`test ? then : else`) becomes a three-argument form in Lykn:

```lisp
(? (> count 1) "items" "item")
```

```javascript
count > 1 ? "items" : "item"
```

### When to Use It

The conditional expression is for simple, inline choices — anywhere you'd use a ternary in JavaScript:

```lisp
(bind label (? (> count 1) "items" "item"))
(bind status (? active "online" "offline"))
(bind sign (? (< n 0) "negative" "non-negative"))
```

```javascript
const label = count > 1 ? "items" : "item";
const status = active ? "online" : "offline";
const sign = n < 0 ? "negative" : "non-negative";
```

### When Not to Use It

For anything more complex than a single expression per branch, use `if` (Chapter 9) or `match` (Chapter 10). Nested ternaries are as unreadable in Lykn as they are in JavaScript — possibly more so, since the nested parentheses compound the confusion rather than relieving it.

An `if` used as a statement can omit its else branch. In a function's
result-tail try, a guard before the final value is a statement. Here the
catch supplies the rejected result.

```lisp
(func allowed :args (:boolean ok) :returns :boolean :body
  (try
    (if (not ok) (throw (new Error "Rejected")))
    true
    (catch error false)))
(bind yes (allowed true))
(bind no (allowed false))
```

When a binding or call consumes the conditional's value, supply both branches.
The same rule applies inside a try.

```lisp,compile-fail
(func invalid :body
  (try (bind value (if true 7)) value (catch error 0)))
```

```lisp
;; Don't do this
(? (< x 0) "negative" (? (> x 0) "positive" "zero"))

;; Do this instead
(if (< x 0)
  "negative"
  (if (> x 0) "positive" "zero"))
```

### Choosing between cases of one family

An expression choice can return different cases from one local data family.
The three-operand `?` chooses between two values. `if` and `cond` can build
larger choices, including nested ones. When each possible normal result
belongs to the same family, a later `match` can check that family's complete
set of cases.

```lisp
(import "@lykn/consl" consl)

(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)
   Waiting))

(bind parcel-code "PKG-2048"
      ship-now true
      dispatch true
      delayed false
      hold false
      first-choice
        (? ship-now
          (Delivery:Shipped parcel-code)
          (Delivery:Collected parcel-code))
      route
        (if dispatch
          (do
            (consl:log "checking route")
            (if delayed Delivery:Waiting first-choice))
          first-choice)
      selected
        (cond
          (hold Delivery:Waiting)
          (:else route)))

(consl:log
  (match selected
    ((Delivery:Collected code) (template "Collected: " code))
    ((Delivery:Shipped code) (template "Shipped: " code))
    (Delivery:Waiting "waiting for a parcel")))
```

It logs `checking route` and `Shipped: PKG-2048`. Change only `ship-now` to
`false` and the match logs `Collected: PKG-2048`. Set `delayed` or `hold` to
`true` to choose the `Waiting` singleton. The `?`, nested `if`, and
`cond` each return cases from `Delivery`, so the match lists all three cases
including `Collected`, even when this run does not select it. The route effect
logs a message without receiving or exposing the chosen delivery.
