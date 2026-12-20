## Cells: Controlled Mutation

Four forms, one concept. Cells are surface Lykn's explicit state container. Kernel passthrough and JavaScript interoperation still have ordinary JavaScript mutation semantics.

### The Four Forms

| Form | Purpose | Compiled output |
|---|---|---|
| `(cell value)` | Create mutable container | `{value: value}` |
| `(express c)` | Read current value | `c.value` |
| `(swap! c f)` | Update via function | `c.value = f(c.value)` |
| `(reset! c v)` | Replace value directly | `c.value = v` |

### In Action

```lisp
(import "@lykn/consl" consl)

(bind counter (cell 0))

;; Read
(consl:log (express counter))   ;; → 0

;; Update via function
(swap! counter (fn (:number n) (+ n 1)))
(consl:log (express counter))   ;; → 1

;; Replace directly
(reset! counter 100)
(consl:log (express counter))   ;; → 100
```

```javascript
import consl from "@lykn/consl";

const counter = {value: 0};

consl.log(counter.value);

counter.value = ((n) => {
  if (typeof n !== "number" || Number.isNaN(n))
    throw new TypeError(
      "anonymous: arg 'n' expected number, got " + typeof n);

  return n + 1;
})(counter.value);
consl.log(counter.value);

counter.value = 100;
consl.log(counter.value);
```

### What Makes Cells Different

**`bind` is still `const`.** The cell itself can't be reassigned. Only its `.value` can change. The binding is immutable; the container's content is mutable. This is the same distinction JavaScript's `const` makes — but in Lykn, the mutability is concentrated in one place and marked with a `!`.

**The cell write forms use `!`.** `swap!` and `reset!` change a cell; `express` reads it. The suffix makes these cell writes easy to spot, but it doesn't mean every form without `!` is pure. A function can log or perform other effects while it computes a value.

**`swap!` takes a function, not a value.** This is the most important detail. `(swap! counter 5)` is not valid. You write `(swap! counter (fn (:number n) (+ n 5)))` or, for simple replacement, `(reset! counter 5)`. The distinction: `swap!` is read-modify-write (the function receives the current value); `reset!` is just write (the old value is ignored).

### A computed value can go straight into a mutation

The value operand of a mutation can be a conditional expression. This parcel
example uses `reset!` for a cell, `set!` for a named property,
`set-symbol!` for a property keyed by a JavaScript `Symbol`, and `swap!` for
an update that also receives an extra argument:

```lisp,run
(import "@lykn/consl" consl)

(bind shipment (obj :status "packed"))
(bind destination-key (Symbol "destination"))
(bind progress (cell "packed"))
(bind scans (cell 2))
(bind dispatch-now true)
(bind use-courier false)
(bind use-locker true)
(bind add-bonus true)

(func announce-text :args (:string message :string value) :returns :string :body
  (consl:log message)
  value)
(func announce-number :args (:string message :number value) :returns :number :body
  (consl:log message)
  value)
(func add-scans :args (:number current :number extra) :returns :number :body
  (+ current extra))

(reset! progress
  (if dispatch-now
    (announce-text "Dispatch branch selected" "in transit")
    (announce-text "Hold branch selected" "queued")))
(consl:log "progress" (express progress))

(set! shipment:status
  (if use-courier
    (announce-text "Courier option selected" "delivered")
    (announce-text "Pickup option selected" "awaiting collection")))
(consl:log "shipment" shipment:status)

(set-symbol! shipment destination-key
  (if use-locker
    (announce-text "Locker option selected" "Locker 12")
    (announce-text "Counter option selected" "Main desk")))
(consl:log "destination" (get shipment destination-key))

(swap! scans add-scans
  (if add-bonus
    (announce-number "Bonus scan selected" 3)
    (announce-number "No bonus selected" 0)))
(consl:log "scans" (express scans))
```

```text
Dispatch branch selected
progress in transit
Pickup option selected
shipment awaiting collection
Locker option selected
destination Locker 12
Bonus scan selected
scans 5
```

For `reset!`, `set!`, and `set-symbol!`, the conditional supplies the value
that is stored. In `swap!`, the conditional supplies the extra number that
`add-scans` adds to the cell's current value. Each chosen branch calls an
`announce` function that logs before returning its value; the other branch
does not run. The lines after each mutation read the actual stored result.
`destination-key` is a symbol value, so `set-symbol!` writes a symbol-keyed
property rather than a string-keyed one. The conditional extra argument to
`swap!` is evaluated once.

Change one flag at a time and run the listing again. The message for the
other branch should appear, and the state line after that mutation should
show the resulting stored value.

**No cell runtime.** `cell` compiles to `{value: x}`. `express` compiles to `.value`. Any JavaScript code can read or write the property. The optional console example above imports `@lykn/consl` explicitly; the cell forms themselves add no runtime dependency.

### Heritage

`cell` from Rust's `Cell<T>` and ML's `ref` cells. `express` from biology — gene expression reads information from a cell without altering it. `swap!` and `reset!` from Clojure's atom operations with the same semantics.
