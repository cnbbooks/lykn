## Functions as Values

Functions in JavaScript — and therefore in Lykn — are first-class values. They can be bound to names, passed as arguments, returned from other functions, and stored in data structures.

### Binding Functions

```lisp
(func double
  :args (:number x)
  :returns :number
  :body (* x 2))

;; Bind an existing function to a new name
(bind transform double)
(transform 5)  ;; → 10

;; Bind an anonymous function
(bind increment (fn (:number x) (+ x 1)))
(increment 5)  ;; → 6
```

### Give a stored callback one signature

Suppose a local callback adds two to a number. We want to give it
another name and still know what it accepts and returns.

```lisp,run
(func stored-results :args () :returns :array :body
  (bind by-two 2)
  (bind (:function (:number) :number) add-two
    (fn (:number value) (+ value by-two)))
  (bind add-two-again add-two)
  (bind (:function (:number) :string) describe
    (fn (:number value) (template value " g")))
  (array (add-two 40) (add-two-again 40) (describe (add-two 40))))

(bind results (stored-results))
(console:log (JSON:stringify results))
results
```

This prints `[42,42,"42 g"]`. In `(:function (:number) :number)`,
the inner list describes the inputs and the last type describes the
result. The alias `add-two-again` keeps the signature. Try replacing
its argument with `"tea"`. The compiler rejects the call.

The closure captures the finite immutable value 2. A parameter
annotated `:number` could also be infinite, so an arbitrary captured
number does not give the same arithmetic proof. A bare `:function`
describes callability without this input/result relationship. An alias
cannot recover exact proof from `:any` or a broad function.

If an ordinary function promises a string, a proved numeric stored
result cannot satisfy it directly. Convert with `(String (add-two 40))`
when text is intended. Other ordinary returns and unknown host results
retain their existing checks, which may be stripped. A factory with a
broad `:function` return remains callable without an inferred exact
signature. For a named generic function, [the earlier identity
example](1-func.html) shows how direct calls choose types independently
and storing the function fixes one signature.

### Functions in Data Structures

```lisp
(bind operations (obj
  :add (fn (:number a :number b) (+ a b))
  :sub (fn (:number a :number b) (- a b))
  :mul (fn (:number a :number b) (* a b))))

((get operations :add) 3 4)  ;; → 7
((get operations :mul) 3 4)  ;; → 12
```

### Why This Matters

First-class functions are why `fn` exists as a separate form. If functions couldn't be values, you'd only ever need `func` — named, declared, called by name. But functions *are* values, and that means you need a way to create them inline, without a name, as arguments to other functions. That's `fn`.

This is also why the Lisp tradition calls functions "first-class citizens" — they have the same rights as any other value. They can go anywhere a number or string can go. The lambda calculus is built on this principle: everything is a function, and functions can operate on other functions. JavaScript inherited this from Scheme. Lykn inherited it from both.
