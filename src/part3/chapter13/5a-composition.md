## From Threading to Composition

“Add two, then double it.”

“Double *what*?”

Exactly. Do you have the number yet?

### A value now, a function for later

If the number is three, `(-> 3 (add-two) (twice))` gives you ten.
The thread starts with a value. Each step receives the answer from
the previous step. Use `->` to put that answer first in the argument
list and `->>` to put it last. For a function of one argument, those
positions coincide.

Suppose instead that the numbers will arrive one at a time. You can
put the thread inside a closure and call it whenever a number turns
up. Or you can give the two functions to a third function that knows
how to connect them. That's *function composition*.

Here we define that third function, `>>>`, in Lykn. Read its name
from left to right. The first function takes an A and produces a B.
The second takes that B and produces a C. The caller gets a function
from A to C.

An exact function type starts with `:->`, followed by the input
types and the result. `(:function (inputs...) result)` is an equal
spelling, so existing annotations can stay. The value-threading form
`->` and the named declaration's `:returns` retain their meanings.

```lisp,run
(func (>>> A B C)
  :args ((:-> (:A) :B) first (:-> (:B) :C) second)
  :returns (:-> (:A) :C)
  :body (fn (:A value) (second (first value))))

(bind (:function (:number) :number) add-two (fn (:number n) (+ n 2)))
(bind (:function (:number) :number) twice (fn (:number n) (* n 2)))

(bind explicit (fn (:number n) (-> n (add-two) (twice))))
(bind saved (>>> add-two twice))
(bind reversed (>>> twice add-two))

(console:log (-> 3 (add-two) (twice)))
(console:log (explicit 3) (explicit 8))
(console:log (saved 3) (saved 8))
(console:log (reversed 3) (reversed 8))
```

```text
10
10 20
10 20
8 18
```

Why does the definition say `(second (first value))` when the call
says `(>>> add-two twice)`? Work from the inside out. The inner call
runs first. The outer call gets its answer. The last line of output
makes the order easy to check. Doubling three and then adding two
gives eight.

Creating `saved` doesn't add or double anything. It saves the two
functions. The work begins when you supply a number. The closure
`explicit` makes a fixed recipe easy to read. The advantage of `>>>`
is that you can supply the steps themselves as arguments.

### What if the first step can fail?

A configuration file says how many times to retry a request. We
have two small jobs. Read a count from a string, then check that the
count is at most ten.

There's a wrinkle. What number should the first step return for
`"oops"`? Zero already means “don't retry”. We need the distinction
we made in [Chapter 10](../../part2/chapter10/8-option-result.html).
A successful read carries a number. A failed read carries a reason.

```text
parse-count    String  → Result<Number, String>
check-limit    Number  → Result<Number, String>
```

Try connecting those signatures with `>>>`. The check would receive
the *entire* result, yet it needs a number. Who opens the envelope?

If you already have a result, `(>>= result check-limit)` does the
job. On `Ok`, it calls `check-limit` with the number and returns
the result of that call directly. Wrapping the answer again would
give you an `Ok` containing another result. On `Err`, it returns
the original error and skips the check.

This operation is called *monadic bind*. You may have met it as
*and-then* or *flat-map*. Lykn's `bind` gives a value a name.
The operation we're calling `>>=` here takes a value in a context
and a function that returns its answer in the same context.

Now suppose you haven't read the file yet. Save both steps with
`(>=> parse-count check-limit)`. Give the saved function some text
later and it will do precisely what
`(>>= (parse-count raw) check-limit)` does. This is *Kleisli
composition*. Look for the single use of `>>=` in the definition
of `>=>` below.

| What do you have? | Ordinary steps | Steps that return a Result |
| --- | --- | --- |
| A value ready for the next step | `(-> n (twice))` | `(>>= result check-limit)` |
| Two functions to save for later | `(>>> add-two twice)` | `(>=> parse-count check-limit)` |

The same idea works for an Option. Pass the payload of `Some` to the
next step and stop on `None`. A nil-safe thread checks for JavaScript
`null` and `undefined`. It can't make that decision for an Option.
In particular, `Some(0)` and `Ok(0)` both have something to pass on.

### A gap in the middle

Our status display expects three fields. It needs a name, a count
and a flag saying whether the item is active. Suppose we know the
count already. Can we save a function that takes just the other two?

```lisp,run
(func format-item
  :args (:string prefix :number count :boolean active)
  :returns :string
  :body (template prefix ":" count ":" active))

(bind with-count
  (fn (:string prefix :boolean active)
    (format-item prefix 0 active)))

(console:log (with-count "items" false))
(console:log (with-count "tasks" true))
```

The two lines are `items:0:false` and `tasks:0:true`. We fixed the
*middle* argument at zero and left the first and last for the caller.
That's *partial application*. A closure lets you put each argument
exactly where it belongs. An underscore in a parameter list would
consume and discard an argument. Here we want to supply one.

### From a setting to a status line

Let's put the pieces together. This time the count comes from the
configuration file. We'll trim the text, read a decimal count,
enforce the limit and display whether retries are enabled.

The helpers in these examples are local functions. Here we define
`>>=` for this particular Result and `>=>` for a pair of steps
starting with a string. The broad `:function` annotations check
that the arguments are callable. They don't prove that the two
signatures fit together as the typed `>>>` did above.

```lisp,run
(type Result :constructors ((Ok :number value) (Err :string reason)))

(func >>= :args (:Result step :function next) :returns :Result
  :body
  (match step
    ((Result:Ok n) (next n))
    ((Result:Err _) step)))

(func >=> :args (:function first :function second) :returns :function
  :body (fn (:string raw) (>>= (first raw) second)))

(func parse-count :args (:string raw) :returns :Result
  :body
  (if (raw:match (regex "^[0-9]+$"))
    (Result:Ok (Number raw))
    (Result:Err "expected digits")))

(func check-limit :args (:number n) :returns :Result
  :body
  (if (<= n 10)
    (Result:Ok n)
    (Result:Err "at most 10 retries")))

(bind read-retries (>=> parse-count check-limit))

(func format-item
  :args (:string prefix :number count :boolean active)
  :returns :string
  :body (template prefix ":" count ":" active))

(func report :args (:string raw) :returns :string
  :body
  (match (-> raw (:trim) (read-retries))
    ((Result:Ok count)
      (let (with-count (fn (:string prefix :boolean active)
                         (format-item prefix count active)))
        (with-count "retries" (> count 0))))
    ((Result:Err reason) (template "error: " reason))))

(console:log (report " 0 "))
(console:log (report "3"))
(console:log (report "oops"))
(console:log (report "12"))
```

```text
retries:0:false
retries:3:true
error: expected digits
error: at most 10 retries
```

Follow the first line back through the program. The thread trims
the spaces. The parser produces `Ok(0)`, so the limit check *runs*.
Inside the successful match arm, `with-count` captures that zero.
The flag is false because zero retries disables retrying. Both
fields make it all the way to the display.

Now compare the last two lines. For `"oops"` the parser supplies
the reason and the limit check never runs. For `"12"` the parser
succeeds and the limit check supplies the reason. The display can
tell you which operation failed without knowing how either one
works.

Try changing ten to twelve in `check-limit` and updating its message.
Which of the four lines should change?

The [next lesson](5b-applied-composition.html) uses lexical imports and
declared owners to compose Option and Result stages in an application.
