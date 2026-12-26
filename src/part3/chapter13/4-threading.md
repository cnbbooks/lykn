## Threading Macros: `->` and `->>`

Pipeline composition. Threading macros take a value and pass it through a series of transformations, eliminating deeply nested function calls.

### `->` Thread-First

Inserts the threaded value as the *first* argument of each step:

```lisp
(-> 5 (+ 3) (* 2))
```

```javascript
(5 + 3) * 2   // → 16
```

The value `5` is threaded into `(+ 3)` as the first argument → `(+ 5 3)` → `8`. Then `8` is threaded into `(* 2)` → `(* 8 2)` → `16`.

### Method Calls in Threading

Use `(:method-name)` to call a method on the threaded value:

```lisp
(-> "hello" (:to-upper-case))
```

```javascript
"hello".toUpperCase()   // → "HELLO"
```

A more complete example:

```lisp
(import "@lykn/consl" consl)
(bind user (obj :name "Duncan"))
(consl:log (-> user
  (get :name)
  (:to-upper-case)
  (:slice 0 3))) ;; DUN
```

This reads: take `user`, get its `:name`, uppercase it, take the first 3 characters. Each step flows naturally from the previous one.

### `->>` Thread-Last

Inserts the threaded value as the *last* argument. Used for collection pipelines where the collection comes last:

```lisp
(import "@lykn/consl" consl)
(func larger-than :args (:number floor :array items) :returns :array
  :body (items:filter (fn (:number n) (> n floor))))
(func scale-items :args (:number factor :array items) :returns :array
  :body (items:map (fn (:number n) (* n factor))))
(consl:log (->> #a(-1 2 3) (larger-than 0) (scale-items 2))) ;; [4, 6]
```

### When to Use Which

`->` inserts the value first, which suits receiver methods and
subject-first functions. `->>` inserts it last, which suits
functions that accept configuration before a collection. Choose the
form that matches each function's argument order.

### Saving the Steps

Threading evaluates the supplied value immediately. A closure can
thread each new input when called.

```lisp,run
(import "@lykn/consl" consl)
(bind (:function (:number) :number) add-two (fn (:number n) (+ n 2)))
(bind (:function (:number) :number) twice (fn (:number n) (* n 2)))
(bind saved (fn (:number n) (-> n (add-two) (twice))))
(consl:log (saved 3) (saved 8)) ;; 10 20
```

For one fixed sequence the closure shows the steps directly. When the
stages themselves vary, a local helper can return a reusable function.
Its order is first stage, then second stage.

```lisp,run
(import "@lykn/consl" consl)
(func (pipe A B C)
  :args ((:function (:A) :B) first (:function (:B) :C) second)
  :returns (:function (:A) :C)
  :body (fn (:A value) (second (first value))))
(bind (:function (:number) :number) add-two (fn (:number n) (+ n 2)))
(bind (:function (:number) :number) twice (fn (:number n) (* n 2)))
(bind saved (pipe add-two twice))
(consl:log (saved 3) (saved 8)) ;; 10 20
```

The helper is defined here in Lykn. Each saved result keeps its
proved input and result types.

### Heritage

The first/last insertion convention comes from Clojure. Lykn also
supports receiver-method steps in thread-first position. Its nil-safe
forms follow JavaScript's null and undefined values.
