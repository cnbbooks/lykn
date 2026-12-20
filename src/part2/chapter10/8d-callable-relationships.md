## A Promise About Two Places at Once

> **Design preview.** This section explores one possible spelling for
> generic functions and callbacks. These examples are for reading. The
> function syntax and checking rules are still under discussion.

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
