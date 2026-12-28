## Composing Applied Values

The previous lesson followed a retry count through a thread. Now imagine
the settings arrive later, and some settings have no retry count at all.
Which part of the work can we save?

### Apply now or save for later

`->` starts with a value and applies each step immediately. The imported
`>>>` takes two functions and returns a function. Its first result
becomes the second function's argument. The intermediate type can differ
from both the input and the output.

```lisp,run
(import "@lykn/fp" (>>> >>= >=>))
(bind (:-> (:number) :string) show (fn (:number n) (String n)))
(bind (:function (:string) :boolean) is-zero (fn (:string s) (= s "0")))
(bind saved (>>> show is-zero))
(console:log (-> 0 (show) (is-zero)))
(console:log (saved 0) (saved 3))
```

Each signature can use either exact spelling `:->` or `:function`.
A bare `:function` promises only callability.
The first line is `true`. The second is `true false`. Creating `saved`
doesn't convert a number. Each call supplies its own number and runs both
steps in order. A closure with an explicit `->` is also useful when the
sequence is fixed in the source.

### A value inside a context

A lookup can return `Some(0)` for a setting that disables retries, or
`None` when the setting is absent. A function that describes a limit can
also return an Option. Ordinary composition would hand it the whole
Option, while it expects the number inside.

The operation `>>=` takes the wrapped value first and the next function
second. On `Some`, it calls the next function with the payload and returns
that function's answer. On `None`, it skips the call. The operation `>=>`
uses `>>=` to save two such functions for later. A direct `match` remains
a useful way to see the branch behaviour.

```lisp,run
;; A retry limit can be zero. A missing key is a separate outcome.
(import "@lykn/fp" ((alias >>> compose) >>= >=>))
(type (Option T)
  :constructors ((Some :T value) None)
  :implements ((>>= join-option)))

(func (join-option A B)
  :args ((:Option :A) option (:function (:A) (:Option :B)) next)
  :returns (:Option :B)
  :body
  (match option
    ((Option:Some value) (next value))
    (Option:None Option:None)))

(bind calls #a())
(bind (:function (:string) (:Option :number)) lookup-limit
  (fn (:string key)
    (calls:push "lookup")
    (if (= key "fast") (Option:Some 0)
      (if (= key "normal") (Option:Some 3) Option:None))))
(bind (:function (:number) (:Option :string)) describe-limit
  (fn (:number limit)
    (calls:push "describe")
    (Option:Some (template "retries=" limit))))

;; The match is the reference for the selected operation.
(bind (:Option :number) input (lookup-limit "fast"))
(bind reference
  (match input
    ((Option:Some value) (describe-limit value))
    (Option:None Option:None)))
(bind (:function ((:Option :number)) (:Option :string)) lift-description
  (fn ((:Option :number) wrapped)
    (match wrapped
      ((Option:Some value) (describe-limit value))
      (Option:None Option:None))))
(calls:splice 0)
(bind ordinary (compose lookup-limit lift-description))
(bind saved (>=> lookup-limit describe-limit))
(if (not (= calls:length 0)) (throw (new Error "early stage")))
(console:log calls:length)
(bind direct (>>= (lookup-limit "fast") describe-limit))

(func show-option :args (:object option) :returns :string :body
  (match option
    ((Option:Some value) value)
    (_ "missing")))

(console:log (show-option reference) (show-option direct)
  (show-option (ordinary "fast")) (show-option (saved "fast")))
(console:log (show-option (saved "normal")) (show-option (saved "missing")))
(console:log (calls:join ","))
```

The first line is zero because saving the functions runs neither stage.
The next line repeats `retries=0` four times. Then we see
`retries=3 missing`. The last line records each lookup and description.
The missing key has no matching description call. The lookup inside
`saved` runs when the function is called. The ordinary composition needs
a lifted description that accepts the entire Option. The direct match
supplies the reference for the successful lookup.

Try reading the four expressions below with the same key in mind.
The example calls `>>>` by its local alias `compose`.

| What do you have? | Expression | What reaches the next function? |
| --- | --- | --- |
| A key to use now | `(-> "fast" (lookup-limit) (lift-description))` | The whole Option |
| Two functions to save | `(compose lookup-limit lift-description)` | The whole Option, when called |
| A lookup result to use now | `(>>= (lookup-limit "fast") describe-limit)` | The number inside Some, if present |
| Two Option-returning functions to save | `(>=> lookup-limit describe-limit)` | The number inside Some, if present, when called |

Change the key to `"missing"`. In the first two rows, `lift-description`
still runs and handles `None`. In the last two, the implementation of
`>>=` handles `None` and `describe-limit` never runs. The four answers
agree. The difference is who has to inspect the Option.

The import brings the operator names into this lexical scope. The local
`Option` declaration names its `>>=` implementation with `:implements`.
The compiler selects the implementation using the proved owner and its
signature. The callback changes the payload from a number to a string.
Here `>=>` is derived from the selected bind operation. The import is a
compiler-provided surface and does not require an `@lykn/fp` runtime
package. A locally shadowing binding follows normal lexical scope.

When the owner comes from another module, a plain import alone supplies
no checked type facts. Use the source-backed type-interface route described
in the language's CLI guide and verify the producer and its dependencies.
Aliases and forwarding must retain the defining owner and its selected
implementation. Similar constructor names or object shapes cannot prove
that relation.

### Changing the middle slot

An envelope can carry metadata alongside its payload. Here the payload is
the middle parameter and the final parameter describes the error type.
The selected operation changes the middle type while keeping the outer
types fixed. The callback supplies the new value and its metadata.

```lisp,run
(import "@lykn/fp" (>>= >=>))
(type (Envelope M T E)
  :constructors ((Ok :M metadata :T value) (Err :E error))
  :implements ((>>= chain-envelope)))
(func (chain-envelope M A B E)
  :args ((:Envelope :M :A :E) current
         (:function (:A) (:Envelope :M :B :E)) next)
  :returns (:Envelope :M :B :E)
  :body
  (match current
    ((Envelope:Ok _ value) (next value))
    ((Envelope:Err reason) (Envelope:Err reason))))
(bind (:function (:number) (:Envelope :string :number :number)) read-count
  (fn (:number n) (Envelope:Ok "retries" n)))
(bind (:function (:number) (:Envelope :string :string :number)) describe
  (fn (:number n) (Envelope:Ok "retries" (String n))))
(bind saved (>=> read-count describe))
(console:log (JSON:stringify (saved 0)))
(console:log (JSON:stringify (saved 3)))
```

The first slot is metadata, the second changes from `number` to
`string`, and the third remains the error type `number`. The calls
produce envelopes containing `"0"` and `"3"`. This operation passes an
error through its error branch.

### Who chooses the error type?

> Parameterise over the things that belong to the caller. Make concrete
> the things that belong to the domain.

Suppose our application accepts a retry count from zero to ten. The
application knows both what a retry count is and why it can be invalid.
A configuration error can carry the original retry error, so a caller can
still inspect the count and the limit.

The application chooses `RetryError` and `ConfigError`. The library
function `map-error` knows neither of those names. Its job is to change
the error type from `E` to `F` while leaving the success type `A` alone.

### The constructor is the adapter

Imagine the validator has already told us that twelve retries exceed
the limit of ten. We need to report a configuration error. Can we
keep the very same error object the validator gave us?

```lisp,run
(type (Result T E)
  :constructors ((Ok :T value) (Err :E error)))

(type RetryError
  :constructors
  ((NegativeRetries :number value)
   (ExcessiveRetries :number value :number maximum)))

(type ConfigError
  :constructors
  ((MissingField :string path)
   (InvalidType :string path :string expected)
   (InvalidRetries :RetryError reason)))

(func (map-error A E F)
  :args ((:Result :A :E) result (:function (:E) :F) convert)
  :returns (:Result :A :F)
  :body
  (match result
    ((Result:Ok value) (Result:Ok value))
    ((Result:Err problem) (Result:Err (convert problem)))))

(bind problem (RetryError:ExcessiveRetries 12 10))
(bind (:Result :number :RetryError) failure (Result:Err problem))
(bind (:Result :number :ConfigError) converted
  (map-error failure ConfigError:InvalidRetries))

(console:log (= converted:error:reason problem))
(console:log (JSON:stringify converted))

(bind (:function (:RetryError) :ConfigError) wrap
  ConfigError:InvalidRetries)
(bind (:Result :number :RetryError) valid (Result:Ok 0))
(bind (:Result :number :ConfigError) accepted (map-error valid wrap))
(console:log accepted:value)
```

The first line prints `true`. Follow the path `converted:error:reason`
back through the two wrappers. We get the original `problem` back,
complete with both the requested count and the limit. Here's the
structure you'll see in the JSON on the second line.

```text
Result:Err
  ConfigError:InvalidRetries
    RetryError:ExcessiveRetries 12 10
```

Where did we tell `map-error` how to wrap the problem? We could have
written a function for the job. Try replacing the expression that
computes `converted` with this one.

```lisp,fragment
(map-error failure
  (fn (:RetryError reason) (ConfigError:InvalidRetries reason)))
```

That function takes a `RetryError` and gives us a `ConfigError`.
Read the declaration of `InvalidRetries` again. Its one field and its
enclosing type give us precisely that signature. We can pass the
constructor itself, as we did in `converted`, or give it a local name
and spell out its signature, as we did with `wrap`.

The last line prints `0`. The `Ok` branch never calls `wrap`. Try
changing that last call to `(map-error valid ConfigError:MissingField)`.
The checker catches the mistake even on this successful input. Both
constructors return a `ConfigError`, but `MissingField` takes a string
and the callback must accept a `RetryError`. A bare `:function` guard
alone could tell us only that the argument is callable.

### A configuration reader for two callers

Now put yourself in the library author's shoes. The reader can report a
missing field and its path without knowing anything about retries. When
a field fails validation, the caller decides how to describe the problem.

Here is a separate program. One caller records a numeric error code
for a monitoring system. Another returns a message for a person.

```lisp,run
(type (ConfigError E)
  :constructors
  ((MissingField :string path)
   (InvalidType :string path :string expected)
   (InvalidValue :string path :E reason)))

(func (invalid-field E)
  :args (:string path :E reason)
  :returns (:ConfigError :E)
  :body (ConfigError:InvalidValue path reason))

(bind (:ConfigError :number) coded (invalid-field "retries" 17))
(bind (:ConfigError :string) explained (invalid-field "retries" "above the limit"))
(console:log (JSON:stringify coded))
(console:log (JSON:stringify explained))
```

Both answers identify the field as `"retries"`. In the first, `reason`
is the number `17`. In the second, it is the string `"above the limit"`.
Try changing just the annotation on `coded` to `(:ConfigError :string)`.
The compiler can see that the number and the requested type disagree.

The two callers can choose different types because they are independent.
Within one Result pipeline, `>>=` keeps the error type fixed. If several
validators need to report different problems, the application can
define one validation error type with a constructor for each problem.

### Compose the reader with a validator

Let's use the library design in a complete example. This caller wants
to keep the offending value and the bound it crossed. The bounds
checker describes both with the same type parameter. Here we choose
`:number`. The reader records the field path and lets the caller
supply the whole bounds error as its reason.

Follow `wrap` and `check-count` below. This time the conversion supplies
a path as well as a reason, and the generic `map-error` checks the
callback signature. Both stages can now report the same error type.

```lisp,run
;; A reusable configuration reader lets its caller choose the reason type.
;; Here the caller supplies numeric bounds errors for decoded settings.
(import "@lykn/fp" (>>> >>= >=>))
(type (Result T E)
  :constructors ((Ok :T value) (Err :E error))
  :implements ((>>= and-then)))

(func (and-then A B E)
  :args ((:Result :A :E) r (:function (:A) (:Result :B :E)) next)
  :returns (:Result :B :E)
  :body
  (match r
    ((Result:Ok a) (next a))
    ((Result:Err e) (Result:Err e))))

(func (map-error A E F)
  :args ((:Result :A :E) result (:function (:E) :F) convert)
  :returns (:Result :A :F)
  :body (match result
    ((Result:Ok value) (Result:Ok value))
    ((Result:Err problem) (Result:Err (convert problem)))))

(type (BoundsError N)
  :constructors ((BelowMinimum :N value :N minimum)
                 (AboveMaximum :N value :N maximum)))
(type (ConfigError E)
  :constructors ((MissingField :string path)
                 (InvalidType :string path :string expected)
                 (InvalidValue :string path :E reason)))

(bind trace #a())
(bind (:function (:string) (:Result :number (:ConfigError (:BoundsError :number)))) lookup
  (fn (:string key)
    (trace:push "L")
    (cond
      ((= key "zero") (Result:Ok 0))
      ((= key "negative") (Result:Ok -1))
      ((= key "high") (Result:Ok 12))
      (:else (Result:Err (ConfigError:MissingField "retries"))))))
(bind (:function (:number) (:Result :number (:BoundsError :number))) validate
  (fn (:number n)
    (trace:push "V")
    (if (< n 0)
      (Result:Err (BoundsError:BelowMinimum n 0))
      (if (> n 10)
        (Result:Err (BoundsError:AboveMaximum n 10))
        (Result:Ok n)))))
(bind (:function ((:BoundsError :number)) (:ConfigError (:BoundsError :number))) wrap
  (fn ((:BoundsError :number) problem)
    (ConfigError:InvalidValue "retries" problem)))
(bind (:function (:number) (:Result :number (:ConfigError (:BoundsError :number)))) check-count
  (fn (:number n) (map-error (validate n) wrap)))
(bind (:function ((:Result :number (:ConfigError (:BoundsError :number)))) (:Result :number (:ConfigError (:BoundsError :number)))) lifted
  (fn ((:Result :number (:ConfigError (:BoundsError :number))) r)
    (match r
      ((Result:Ok n) (check-count n))
      ((Result:Err e) (Result:Err e)))))
(bind ordinary (>>> lookup lifted))

;; Save two stages as a function, or name the key and handle one lookup.
(bind run (>=> lookup check-count))
(func read-retries
  :args (:string key)
  :returns (:Result :number (:ConfigError (:BoundsError :number)))
  :body (>>= (lookup key) check-count))

;; Match explicitly for the reference, then compare the three joins.
(bind (:Result :number (:ConfigError (:BoundsError :number))) input (lookup "zero"))
(bind reference
  (match input
    ((Result:Ok n) (check-count n))
    ((Result:Err e) input)))
(bind direct (>>= (lookup "zero") check-count))
(console:log (JSON:stringify reference) (JSON:stringify direct)
  (JSON:stringify (ordinary "zero")) (JSON:stringify (run "zero")))
(console:log (JSON:stringify (run "negative")) (JSON:stringify (run "high")))
(console:log (JSON:stringify (run "missing")))
(console:log (trace:join ""))

;; Error conversion retains the original domain value as its cause.
(bind (:Result :number (:BoundsError :number)) failure (validate -1))
(bind converted (map-error failure wrap))
(bind original-reason
  (match failure ((Result:Err reason) reason) (_ null)))
(bind converted-reason
  (match converted ((Result:Err (ConfigError:InvalidValue _ reason)) reason) (_ null)))
(console:log (= original-reason converted-reason))

;; Compare both readers on a validation failure and a missing field.
(trace:splice 0)
(console:log (= (JSON:stringify (run "high"))
                (JSON:stringify (read-retries "high"))))
(console:log (= (JSON:stringify (run "missing"))
                (JSON:stringify (read-retries "missing"))))
(console:log (trace:join ""))
```

The lookup supplies zero, minus one or twelve for the named settings.
An unknown key produces a missing-field error before validation.
The errors retain the negative count and the excessive count with its limit.
The first line shows the match, direct bind, ordinary composition and
contextual composition agreeing on zero.

Read the trace `LVLVLVLVLVLVL` in pairs. Each of the four runs with
zero does a lookup and a validation. So do the negative count and the
excessive count. The final `L` stands alone because the missing field
stops the computation before validation.

The identity check prints `true`. The wrapper contains the very same
bounds error we got from validation. Putting `map-error` inside
`check-count` matters here. Only validation can produce an invalid
retry count. A missing field already has the right error type.

### Name a pipeline or write a function?

Read `lookup` and `(lookup key)` aloud. The first names a function.
The second calls it. That small difference determines which arrow to use.

| What are you writing? | Expression | What do you get? |
| --- | --- | --- |
| A pipeline to name with `bind` | `(>=> lookup check-count)` | A function waiting for a key |
| A body that already has a `key` | `(>>= (lookup key) check-count)` | The Result for this key |

Use `bind` when the expression already makes the function you want.
In `(bind run (>=> lookup check-count))`, neither stage runs until
you call `run`. There's no need to invent a parameter just to pass it on.

Use `func` when you want to name the parameters, state a contract or
write the steps that handle one request. In the example above,
`read-retries` tells you what you can pass in and what can come back.
Give it a string key. On success you get a number. On failure you get
a configuration error that can carry the original bounds error.

When `>>=` receives its first argument, the lookup has already produced
a Result. On success, `check-count` gets the number inside. On failure,
the missing-field error passes straight through. If you put
`(>=> lookup check-count)` in that body, you'd return a function and
leave the caller's key unused. You could write `(run key)` instead.
The choice of operator follows from what you have at that point in
the program. Either declaration can use a saved pipeline.

The last two comparisons print `true`. Read the final trace `LVLVLL`
as `LV LV` for `"high"` and `L L` for `"missing"`. Each reader validates
twelve. Neither tries to validate a missing setting.
