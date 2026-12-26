## Closures

A function captures the bindings from its enclosing scope. The captured environment travels with the function wherever it goes. This is a closure, and it is the mechanism that makes functional programming work.

### The Pure Pattern

```lisp
(import "@lykn/consl" consl)
(func make-greeter
  :args (:string prefix)
  :returns :function
  :body (fn (:string name) (template prefix ", " name "!")))

(bind hello (make-greeter "Hello"))
(bind howdy (make-greeter "Howdy"))

(consl:log-lines-with
  (fn (:function step) (step))
  #a(
    (fn () (hello "World"))
    (fn () (howdy "Partner"))))
```

`hello` and `howdy` are closures. Each one remembers the `prefix` it was created with. `hello` always knows that `prefix` is `"Hello"`. `howdy` always knows that `prefix` is `"Howdy"`. The value is captured at creation time and doesn't change.

### Returning an Exact Signature

The greeter above promises a broad `:function`. When a local factory can
prove its closure's inputs and result, it can retain that information:

```lisp,run
(func make-step :args () :returns (:function (:number) :number) :body
  (bind by 2)
  (fn (:number n) (+ n by)))
(bind step (make-step))
(bind saved step)
(console:log (step 40) (saved 3))  ;; 42 5
```

The inner list names the input types and the final `:number` names the
result. `saved` keeps the same signature as `step`. A string argument is
rejected. The local offset 2 is finite, whereas an arbitrary `:number`
could be infinite. A runtime finite guard does not refine its static type.
For the broader callback pattern, see [Functions as Values](8-functions-as-values.html).

A generic factory can capture a scalar with its declared type parameter.
Each call fixes the returned signature independently:

```lisp,run
(func (capture A) :args (:A value) :returns (:function () :A) :body
  (fn () value))
(bind number-answer (capture 42))
(bind text-answer (capture "tea"))
(console:log (number-answer) (text-answer))  ;; 42 tea
```

The retained proof covers stable numbers, strings and booleans. Mutable
objects, including aliases to them, need stronger lifetime evidence than this
pattern supplies.

### The Stateful Pattern

Closures can also capture cells — creating functions with mutable internal state:

```lisp
(func make-counter
  :args (:number start)
  :returns :function
  :body
  (bind count (cell start))
  (fn ()
    (swap! count (fn (:number n) (+ n 1)))
    (express count)))

(bind counter (make-counter 0))
(counter)  ;; → 1
(counter)  ;; → 2
(counter)  ;; → 3
```

Each call to `counter` updates the same cell. The cell is captured by the closure, not copied. This is the standard pattern for encapsulated state in functional languages — the state is invisible from outside, accessible only through the returned function.

### Why Immutability Helps

In JavaScript, a closure over a JavaScript `let` variable can observe a later reassignment:

```javascript
let greeting = "Hello";
const greet = (name) => `${greeting}, ${name}!`;
greeting = "Goodbye";
greet("World");  // → "Goodbye, World!" — surprise!
```

In Lykn, both `bind` and surface `let` create immutable bindings. A closure's captured binding cannot later be reassigned. If it holds a cell, the contained value can change explicitly; if it holds an object, the object's properties retain ordinary JavaScript semantics. Binding immutability keeps the name stable without freezing every referenced value.

The factories above return a broad `:function`. Their results remain
callable, but the return annotation does not preserve an exact input
and result signature. For a local callback whose signature you want
to retain through an alias, see [Functions as Values](8-functions-as-values.html).

### The Lambda Papers Connection

Closures are what make lambda powerful. A lambda that can't capture its environment is just a code block — useful for control flow, but not for abstraction. A lambda that captures its environment is something richer: it has state (the captured bindings) and behaviour (the body). This is the insight Steele and Sussman articulated in the Lambda Papers: actors and lambdas are the same thing. An object with one method is a closure. A closure with mutable state is an object. The difference is syntax, not substance.
