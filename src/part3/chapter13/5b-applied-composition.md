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
(bind (:function (:number) :string) show (fn (:number n) (String n)))
(bind (:function (:string) :boolean) is-zero (fn (:string s) (= s "0")))
(bind saved (>>> show is-zero))
(console:log (-> 0 (show) (is-zero)))
(console:log (saved 0) (saved 3))
```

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

### Validate retries and translate the error

A configuration reader needs to distinguish a missing setting from an
invalid count. A negative count and a count above ten carry different
details. Preserve those details in a `RetryError`, then explicitly
translate that error into the `ConfigError` expected by the next stage.

The types and functions here are local examples. The `map-error`
helper changes only the error type. Its typed `wrap` callback supplies
the conversion needed by `>=>`. The ordinary composition uses a lifted
function that handles both branches of the Result.

```lisp,run
;; Read a decoded retry setting from configuration and validate its range.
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

(type (RetryError N)
  :constructors ((NegativeRetries :N value)
                 (ExcessiveRetries :N value :N maximum)))
(type (ConfigError E)
  :constructors ((MissingField :string path)
                 (InvalidRetries :E reason)))


(bind trace #a())
(bind (:function (:string) (:Result :number (:ConfigError (:RetryError :number)))) lookup
  (fn (:string key)
    (trace:push "L")
    (cond
      ((= key "zero") (Result:Ok 0))
      ((= key "negative") (Result:Ok -1))
      ((= key "high") (Result:Ok 12))
      (:else (Result:Err (ConfigError:MissingField "retries"))))))
(bind (:function (:number) (:Result :number (:RetryError :number))) validate
  (fn (:number n)
    (trace:push "V")
    (if (< n 0)
      (Result:Err (RetryError:NegativeRetries n))
      (if (> n 10)
        (Result:Err (RetryError:ExcessiveRetries n 10))
        (Result:Ok n)))))
(bind (:function ((:RetryError :number)) (:ConfigError (:RetryError :number))) wrap
  (fn ((:RetryError :number) problem)
    (ConfigError:InvalidRetries problem)))
(bind (:function (:number) (:Result :number (:ConfigError (:RetryError :number)))) check-count
  (fn (:number n) (map-error (validate n) wrap)))
(bind (:function ((:Result :number (:ConfigError (:RetryError :number)))) (:Result :number (:ConfigError (:RetryError :number)))) lifted
  (fn ((:Result :number (:ConfigError (:RetryError :number))) r)
    (match r
      ((Result:Ok n) (check-count n))
      ((Result:Err e) (Result:Err e)))))
(bind ordinary (>>> lookup lifted))
(bind run (>=> lookup check-count))
;; Match explicitly for the reference, then compare the three joins.
(bind (:Result :number (:ConfigError (:RetryError :number))) input (lookup "zero"))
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
(bind (:Result :number (:RetryError :number)) failure (validate -1))
(bind converted (map-error failure wrap))
(bind original-reason
  (match failure ((Result:Err reason) reason) (_ null)))
(bind converted-reason
  (match converted ((Result:Err (ConfigError:InvalidRetries reason)) reason) (_ null)))
(console:log (= original-reason converted-reason))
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

The last check prints `true`. The wrapper contains the very same
retry error we got from validation. Putting `map-error` inside
`check-count` matters here. Only validation can produce an invalid
retry count. A missing field already has the right error type.

For a concrete error type, the constructor itself can be the conversion
callback. Here the retry error carries the original cause. The check
compares both the wrapped error and the cause by identity. The
`:function` annotation checks callability here. It does not check a
generic callback signature. The generic example above uses a typed
wrapper for its constructor.

```lisp,run
(type RetryError :constructors
  ((NegativeRetries :number value :object cause)
   (ExcessiveRetries :number value :number maximum :object cause)))
(type ConfigError :constructors ((InvalidRetries :RetryError reason)))
(type RetryResult :constructors ((Ok :number value) (Err :RetryError error)))
(type ConfigResult :constructors ((Ok :number value) (Err :ConfigError error)))

(func map-error
  :args (:RetryResult result :function convert)
  :returns :ConfigResult
  :body
  (match result
    ((RetryResult:Ok value) (ConfigResult:Ok value))
    ((RetryResult:Err problem) (ConfigResult:Err (convert problem)))))

(bind cause (new Error "configuration source"))
(bind problem (RetryError:NegativeRetries -1 cause))
(bind failed (RetryResult:Err problem))
(bind translated (map-error failed ConfigError:InvalidRetries))
(bind preserved
  (match translated
    ((ConfigResult:Err (ConfigError:InvalidRetries reason))
      (and (= reason problem)
        (match reason
          ((RetryError:NegativeRetries value original-cause)
            (and (= value -1) (= original-cause cause)))
          (_ false))))
    (_ false)))
(if (not preserved) (throw (new Error "cause or reason changed")))
(console:log preserved)
```
