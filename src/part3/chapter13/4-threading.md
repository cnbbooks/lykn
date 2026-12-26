## Threading Macros: `->` and `->>`

Threading macros take a value and pass it through a series of transformations, eliminating deeply nested function calls.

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

What if you know the steps today and the input won't arrive until
tomorrow? [From Threading to Composition](5a-composition.html) shows
how to save the steps as a function, including steps that can fail.

### Heritage

The first/last insertion convention comes from Clojure. Lykn also
supports receiver-method steps in thread-first position. Its nil-safe
forms follow JavaScript's null and undefined values.
