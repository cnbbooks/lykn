## A Promise About Two Places at Once

> **Design preview.** This section teaches the agreed design for generic
> functions and callbacks. The generic forms await compiler support.
> The last experiment runs on the current compiler.

You're handed a little function and promised that, whatever you give it,
you'll get back a value of the same type. You try `42`. You get `42`.
How much have you learnt?

```lisp,skip
(func (identity A)
  :args (:A x)
  :returns :A
  :body x)

(func (always-forty-two A)
  :args (:A x)
  :returns :A
  :body 42)
```

Both bodies would pass your experiment. Now try `"tea"`. The second
function breaks its promise. We'd like the compiler to spot that **even
if nobody calls it**. When checking the definition, it has to reason
about A without knowing which type a caller will choose.

You may have seen this written as `∀ A. A → A`. The little upside-down
A means *for every*. In Lykn the declaration head `(identity A)` is where
we introduce that “every”. A function returning 42 would have to persuade
us that 42 is a perfectly good customer, date and shipping address.

The type alone doesn't promise that a function returns the *same value*.
For instance, `∀ A. (A, A) → A` would let us return either argument.
It doesn't promise termination or freedom from side effects, either.

```lisp,skip
(bind count (identity 42))
(bind drink (identity "tea"))
(bind (:function (:number) :number) copy-number identity)
```

The first call chooses a number. The second starts afresh. The binding
chooses one job for the function, copying numbers. In
`(:function (:number) :number)`, the inner parentheses are the list of
inputs. The last type describes the answer.

That's the idea behind *rank one*. The named definition makes a promise
for every A. A particular callback slot can ask for one instance of it.
The slot doesn't get to demand a callback it can use at several different
types of its own choosing.

### How far should the checker look?

```lisp,skip
(func (empty-option A)
  :args ()
  :returns (:Option :A)
  :body Option:None)

(bind waiting (empty-option))
(bind (:Option :Customer) pending (empty-option))
```

The definition is fine. Returning an empty option works for every A.
The first call is a different matter. Which A did we mean *this time*?
The second binding supplies the missing information. An enclosing return
type or a typed parameter can do the same job.

```lisp,skip
(func pending-customer
  :args ()
  :returns (:Option :Customer)
  :body (empty-option))

(greet (empty-option))
```

Here `greet` is the function from the [customer lookup](8a-parametric-types.html).
It expects an optional customer. Notice how little you had to read.
An initializer, its immediate context and the signatures it uses should
be enough. Adding a use of `waiting` a hundred lines later shouldn't change
the meaning of the first call.

| A callable type | A job for it |
| --- | --- |
| `(:function () :number)` | Produce the next ticket number |
| `(:function (:number) :string)` | Format a balance |
| `(:function (:number :number) :number)` | Add two charges |
| `(:function (:Customer) :boolean)` | Test a customer |
| `(:function (:A) :B)` | Transform an A into a B |
| `(:function (:A) (:Result :B :E))` | Try that transformation and explain a failure |

The empty input list in the first row matters. It tells us to call a
function to get the number. We don't have the number yet.

### What changes? What stays put?

Let's write a little function that operates on a successful result.
Look for the letter that occurs in the input and output but never in
the callback.

```lisp,skip
(func (map-result A B E)
  :args ((:Result :A :E) result (:function (:A) :B) transform)
  :returns (:Result :B :E)
  :body
  (match result
    ((Result:Ok value) (Result:Ok (transform value)))
    ((Result:Err error) (Result:Err error))))
```

It's E. The transformation never sees an error. If the input is an
error, the function can pass it along without knowing a single thing
about it. In the other arm, `transform` tells us how to get from A to B.

```lisp,skip
(bind (:Result :number :string) initial (Result:Ok 41))
(bind incremented (map-result initial (fn (:number n) (+ n 1))))
(bind shown (map-result incremented (fn (:number n) (String n))))
```

Read the values down the page. We get `Ok 41`, `Ok 42`, then `Ok "42"`.
Replace the initializer with `(Result:Err "offline")` and we carry that
message past both transformations. Neither callback runs. A callback
taking a string in the first call would still be a mistake. The
signature must work for the success case too.

Suppose we format a balance instead. Try covering the last line of the
diagram and filling it in from the two lines above it.

```lisp,skip
(bind (:Result :number :string) balance (Result:Ok 42))
(bind formatted
  (map-result balance
    (fn (:number amount) (template "$" amount))))
```

```text
                        success       error
  balance              A = number    E = string
  format the amount    B = string        │
                            │             │
  formatted              Result<string, string>
```

The two strings have different histories. One came from the dollar sign
and the amount. The other came from a failure we could have received
before formatting even began.

### Follow a credit balance through a web app

Here's a separate example with a richer customer record. Our REST
adapter returns a completed lookup with the `ApiError` family from
[the campaign screen](8c-remote-data.html). This endpoint treats
a missing customer as an error.

```lisp,skip
(type Customer
  (Record :string id :string name :number credit))

(func fetch-customer
  :args (:string id)
  :returns (:Result :Customer :ApiError)
  :body (lookup-and-decode-customer id))

(func customer-credit
  :args (:Customer customer)
  :returns :number
  :body customer:credit)

(func format-credit
  :args (:number amount)
  :returns :string
  :body (template "$" amount))

(bind customer (fetch-customer "C42"))
(bind credit (map-result customer customer-credit))
(bind display (map-result credit format-credit))
```

| Name | Inferred type |
| --- | --- |
| `customer` | `(:Result :Customer :ApiError)` |
| `credit` | `(:Result :number :ApiError)` |
| `display` | `(:Result :string :ApiError)` |

Neither little function has to know what an HTTP failure is. If we need
only the label, the same computation reads nicely as a pipeline.

```lisp,skip
(bind display
  (-> (fetch-customer "C42")
      (map-result customer-credit)
      (map-result format-credit)))
```

Take out the middle line. The error belongs right at the surviving
`map-result` call. Here's the sort of explanation we want the compiler
to give after expanding the threading form.

```text
  The result contains a Customer.
  format-credit expects a number.

  Expected callback    (:function (:Customer) :B)
  Supplied callback    (:function (:number) :string)
```

We forgot to extract the credit. No amount of guessing B can repair the
input type.

### Who gets to choose A?

```lisp,skip
(bind same-balance (map-result balance identity))
(bind same-customer (map-result customer identity))
```

The first use of `identity` returns the number unchanged. The second
returns the very same customer object. No cloning is involved.
Each caller chooses once. Here `map-result` is a **higher-order** function, a function
that takes another function, and rank one handles it beautifully.

Now give one callback to a function we'll call `use-twice`. Imagine these
two lines inside its body.

```lisp,skip
(console:log (callback 42))
(console:log (callback "Alice"))
```

We want to know that the first answer is a number and the second a string.
A callback with dynamic arguments and a dynamic result would lose both
relationships. This time `use-twice` wants to pick two different types
for the **same** parameter. Look where “for every” would have to go.

```text
  identity      ∀ A. A → A
  use-twice     (∀ A. A → A) → void
```

That second promise is called *rank two*. We've moved the quantifier
inside the input. We can pass functions around and build the whole
pipeline above without asking Lykn to support that extra promise.

### Four ways to finish the job

Read each signature below as a question about which letters can change.
We've already written `map-result`. Here are the other three definitions.

```lisp,skip
(func (map-error A E F)
  :args ((:Result :A :E) result (:function (:E) :F) convert)
  :returns (:Result :A :F)
  :body
  (match result
    ((Result:Ok value) (Result:Ok value))
    ((Result:Err error) (Result:Err (convert error)))))

(func (and-then-result A B E)
  :args ((:Result :A :E) result (:function (:A) (:Result :B :E)) next)
  :returns (:Result :B :E)
  :body
  (match result
    ((Result:Ok value) (next value))
    ((Result:Err error) (Result:Err error))))

(func (fold-result A E R)
  :args ((:Result :A :E) result
         (:function (:A) :R) on-ok
         (:function (:E) :R) on-error)
  :returns :R
  :body
  (match result
    ((Result:Ok value) (on-ok value))
    ((Result:Err error) (on-error error))))
```

| Helper | Callback's job | What comes back |
| --- | --- | --- |
| `map-result` | Change A into B | `(:Result :B :E)` |
| `map-error` | Change E into F | `(:Result :A :F)` |
| `and-then-result` | Change A into `(:Result :B :E)` | `(:Result :B :E)` |
| `fold-result` | Give two ways to get R, one from A and one from E | `:R` |

Why two ways to get the same answer? Suppose we're painting a label.

```lisp,skip
(fold-result shown
  (fn (:string text) text)
  (fn (:string reason) (template "Unavailable — " reason)))
```

Either way we get text. Change the second handler to return `0` and
ask the checker which type it chose for R. It shouldn't be able to
choose one. A branch that throws never hands a value to the label.

### Back to that configuration file

Go back to [the four nested matches](8b-config-results.html). Could we feed
`read-text` straight into `parse-json`?

```lisp,skip
(and-then-result (read-text path) parse-json)
```

The success types fit beautifully. The errors don't. One step speaks
`FileError`, the other `ParseError`. The two occurrences of E in the
sequencing relationship require a common language. We already invented
one, `ConfigError`. Let's translate each failure as close as possible to
the step that produced it.

```lisp,skip
(func load-config
  :args (:string path)
  :returns (:Result :Config :ConfigError)
  :body
  (let (text (map-error (read-text path)
                (fn (:FileError e) (ConfigError:ReadFailure path e)))
        json (and-then-result text
                (fn (:string s)
                  (map-error (parse-json s)
                    (fn (:ParseError e) (ConfigError:ParseFailure path e)))))
        config (and-then-result json
                  (fn (:JsonValue j)
                    (map-error (decode-config j)
                      (fn (:DecodeError e) (ConfigError:DecodeFailure path e))))))
    (and-then-result config
      (fn (:Config c)
        (map-error (validate-config c)
          (fn (:ValidationError e) (ConfigError:ValidationFailure path e)))))))
```

This is a replacement for the earlier definition. The names `text`,
`json` and `config` each stand for a whole Result. Run the missing-comma
experiment again. The parsing callback runs once. The decoding and
validation callbacks run zero times. We keep the same path and original
parse error. If we used `map-result` for the parsing step, we'd get an
`Ok` containing another Result. Sequencing saves us that extra layer.

Notice where the work is done. Arguments are evaluated before an ordinary
call. Putting `parse-json` **inside** a callback lets us skip it. Passing
the result of parsing as an eager argument would spend the effort already.
A thrown exception still propagates.

### A function type doesn't tell you what else a function does

Here is a small experiment you can run on today's compiler. The callback
takes a number and returns a number. Watch the other value.

```lisp,run
(type Reading (Sample :number value) Missing)
(bind reading (Reading:Sample 17))
(bind alias reading)
(func increment
  :args (:number n)
  :returns :number
  :body
  (set! alias:value "changed")
  (+ n 1))
(console:log (increment 41) reading:value)
```

It prints `42 changed`. We passed a number. We didn't pass the reading.
The function could still reach it. A future checker needs to account for
writes through captured names as well as arguments.

For the same reason, lending a writable `(:Option :number)` to someone
who expects `(:Option :any)` would be unsafe. They could write a string
that your code would later use as a number. Keeping the type arguments
fixed in both directions is called *invariance*.

A family token can still identify the owner after a payload changes.
It can't tell you the erased type arguments or what a field holds now.
Check the value you actually read from JavaScript and build a fresh
local value from that snapshot. If the check matters in stripped code,
make it part of the program's ordinary control flow. An assertion that
disappears on the way to production can't do that job.

[What if we freeze the reading?](8da-what-stays-put.html) Let's try it.
