## `genfunc`: Named Generators

A generator is a function that can pause and resume, producing values lazily via `yield`. Lykn's `genfunc` form mirrors `func` — keyword-labeled clauses, typed parameters, and a new `:yields` annotation for per-yield type checking.

### Basic Generator

```lisp
(genfunc range
  :args (:number start :number end)
  :yields :number
  :body
  (for (let i start) (< i end) (+= i 1)
    (yield i)))
```

```javascript
function* range(start, end) {
  if (typeof start !== "number" || Number.isNaN(start))
    throw new TypeError(
      "range: arg 'start' expected number, got " + typeof start);

  if (typeof end !== "number" || Number.isNaN(end))
    throw new TypeError(
      "range: arg 'end' expected number, got " + typeof end);

  for (let i = start; i < end; i += 1) {
    yield (() => {
      const yv__gensym0 = i;
      if (typeof yv__gensym0 !== "number" || Number.isNaN(yv__gensym0))
        throw new TypeError(
          "range: yield expected number, got " + typeof yv__gensym0);
      return yv__gensym0;
    })();
  }
}
```

### What `:yields` Does

The `:yields :number` annotation generates a runtime type check on every `yield` expression — the yielded value is wrapped in an IIFE that validates the type before yielding. This catches type errors *at the production site*, not at the consumption site.

Without `:yields`, `yield` passes values through unchecked:

```lisp
(genfunc count-up
  :body
  (let i 0)
  (while true
    (yield i)
    (+= i 1)))
```

### Consuming Generators

Generators are iterable — they implement the iteration protocol automatically:

```lisp
(import "@lykn/consl" consl)

;; for-of
(for-of n (range 0 5)
  (consl:log n))      ;; 0, 1, 2, 3, 4

;; Spread into array
(bind nums (array (spread (range 0 5))))  ;; [0, 1, 2, 3, 4]

;; Manual iteration
(bind r (range 0 3))
(consl:log (r:next))  ;; { value: 0, done: false }
(consl:log (r:next))  ;; { value: 1, done: false }
(consl:log (r:next))  ;; { value: 2, done: false }
(consl:log (r:next))  ;; { value: undefined, done: true }
```

The manual calls stay separate: each result is logged before the next call advances the same iterator.

### Two Selections from One Iterable

A named synchronous generator can select two typed parent objects through one
array formal. The iterable below records when Lykn consumes and closes it. The
setup runs when `read-two` is called. The selected-parent checks and body wait
until the first `next()`.

```lisp
(bind _trace (array))

(func selected :args (:string key :string marker :any value) :returns :object
  :body
  (bind parent (obj))
  (Object:define-property parent key
    (obj :get (fn ()
      (_trace:push marker)
      value)))
  parent)

(func entries :args (:any first :any second) :returns :object
  :body
  (bind source (obj))
  (Object:define-property source Symbol:iterator
    (obj :value (fn ()
      (_trace:push "iterator")
      (bind count (cell 0))
      (obj
        :next (fn ()
          (swap! count (fn (:number n) (+ n 1)))
          (bind step count:value)
          (_trace:push (template "next-" step))
          (obj :done false :value (? (= step 1) first second)))
        :return (fn ()
          (_trace:push "close")
          (obj :done true))))))
  source)

(genfunc read-two
  :args ((array
    (object (alias :object left-parent (object :any left)))
    (object (alias :object right-parent (object :any right)))))
  :body
  (_trace:push "body")
  (yield left)
  (yield right))

(bind _valid
  (read-two
    (entries
      (selected "leftParent" "select-left" (obj :left "alpha"))
      (selected "rightParent" "select-right" (obj :right "beta")))))
(console:log "setup" (JSON:stringify (_trace:slice)))
(console:log "first" (JSON:stringify (_valid:next)))
(console:log "after first" (JSON:stringify (_trace:slice)))

(_trace:splice 0)
(bind _invalid
  (read-two
    (entries
      (selected "leftParent" "select-left" (obj :left "alpha"))
      (selected "rightParent" "select-right" "not an object"))))
(console:log "invalid setup" (JSON:stringify (_trace:slice)))
(try
  (console:log "invalid first" (JSON:stringify (_invalid:next)))
  (catch error
    (console:log "rejected" error:name (JSON:stringify (_trace:slice)))))
```

The first `setup` trace lists `iterator`, `next-1`, `select-left`, `next-2`,
`select-right`, and `close`. Those events all occur during the call. The
successful first `next()` adds `body` and yields `alpha`. In the
invalid case, the string reaches the second `:object` parent check. That error
occurs on the first `next()`, after the same setup trace and before `body` is
added. The leaf bindings are `:any`, so it is the selected parent that rejects
the string.
This example shows two flat typed object selections in one array formal of a
named synchronous `genfunc`.

### `yield*` — Delegation

`yield*` delegates to another iterable, yielding each of its values:

```lisp
(import "@lykn/consl" consl)

(genfunc concat-iters
  :args (:any a :any b)
  :body (yield* a) (yield* b))

(for-of n (concat-iters #a(1 2) #a(3 4))
  (consl:log n))      ;; 1, 2, 3, 4
```

### Infinite Generators

Generators can be infinite — they yield forever until the consumer stops asking:

```lisp
(genfunc fibonacci
  :yields :number
  :body
  (let a 0)
  (let b 1)
  (while true
    (yield a)
    (let temp a)
    (= a b)
    (= b (+ temp b))))
```

Consume with `break` or `take`:

```lisp
(import "@lykn/consl" consl)

(bind count (cell 0))
(for-of n (fibonacci)
  (consl:log n)
  (swap! count (fn (:number c) (+ c 1)))
  (if (>= (express count) 10) (break)))
```

Generators are lazy — they compute the next value only when `next()` is called. This is what makes infinite sequences practical: memory usage is constant regardless of how many values are produced.
