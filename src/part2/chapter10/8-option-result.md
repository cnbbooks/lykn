## What Does a Missing Customer Weigh?

Suppose you look up a customer and get back `Option:None`. A colleague
looks up the shipping weight of a parcel and gets exactly the same answer.
Can you add the two answers together?

It's a silly question. But notice how much you knew when you answered it.
You remembered what each lookup *would have found*. Neither value told
you that. The question you asked did.

### Start with a parcel

Try this complete program. We declare our own `Option` because the compiler
doesn't supply the constructors for us.

```lisp,run
(type Option :constructors ((Some :number value) None))

(bind weight (Option:Some 0))
(console:log
  (match weight
    ((Option:Some grams) (template grams " g"))
    (Option:None "unknown")))
```

That prints `0 g`. A weight of zero is information. Replace
`(Option:Some 0)` with `Option:None` and you get `unknown`.
Testing the number for truthiness would have thrown away that distinction.

For the customer lookup we'd like to keep the two cases and change just
one thing, the type of the value inside `Some`. Give that changing part
a name.

```lisp,run
(type (Option T)
  :constructors
  ((Some :T value)
   None))
```

Read the first line aloud. “An Option of T.” The head introduces `T`.
The field uses it as `:T`, in exactly the place where we wrote `:number`.
`None` doesn't mention `T` at all. It still belongs to the family.

### Which kind of absence?

The `Some` case carries a clue. Here `0` tells the checker that
`T` is `:number`. The `None` case carries no clue. Put the type
before the binding name, in the same position as `:number` in
`(bind :number grams 0)`.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))

(bind present (Option:Some 0))
(bind (:Option :number) missing-weight Option:None)
(bind (:Option :string) missing-name Option:None)

(console:log present:value)
(console:log missing-weight:tag missing-name:tag)
(console:log (= missing-weight missing-name))
```

The program prints `0`, then `None None`, then `true`. The two
bindings answer different questions. At runtime the empty case has no
fields, so both use the same singleton. Type arguments are checked in
the source and erased in JavaScript.

Try giving the empty case its own file without an expected type.

```lisp,skip
(type (Option T) :constructors ((Some :T value) None))
(bind missing Option:None)
```

`lykn check` stops at the initializer. It can identify `Option`, but
it still needs a type for `T`. A later use comes too late to fill that
slot. Supply an applied type at the binding where you create the value.

### Two questions, two slots

Suppose the lookup can also fail because the server is unavailable.
“The server answered and found no parcel” and “the server never answered”
call for different actions. Where would you put the second possibility?

```lisp,run
(type (Option T) :constructors ((Some :T value) None))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(type (Lookup A)
  :constructors
  ((Reply
     (:Result (:Option :A) :string) answer)))
```

Build the field type one layer at a time. Start with the parameter `:A`.
`(:Option :A)` describes an optional value. Place that type in
`(:Result (:Option :A) :string)` to describe a result whose success
contains the optional value and whose failure contains a string.
The complete type precedes the field name `answer`.

Read the type of `answer` from the outside in. `Result` asks two questions.
What does a successful reply contain? An `Option` of whatever we asked
for. What explains a failure? A string. Now read it from the inside out.
If `A` stands for a weight, the three possibilities are a measured weight,
a successful search with no weight on file, and a failed search.

Count the slots. `Reply` has **one field**. Its type, `Result`, takes
**two type arguments**. That's the distinction behind the word *arity*.
Can you find the missing piece in this file?

```lisp,skip
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(type (Lookup A) :constructors ((Reply (:Result :A) answer)))
```

`:A` fills the success slot. The compiler still needs a type for the
error. Keep a single field and supply both arguments.

```lisp,run
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(type (Lookup A) :constructors ((Reply (:Result :A :string) answer)))
```

### A successful request still has an error type

A REST server has just returned a parcel's weight. The success payload
gives us `:number`. Can the checker tell what a failed request would
have returned?

```lisp,skip
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(bind answer (Result:Ok 42))
```

It can solve `T`. There's no evidence for `E`. Write an annotation
that describes the whole response, including the path this request
didn't take.

```lisp,run
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(bind (:Result :number :string) answer (Result:Ok 42))
(bind (:Result :number :string) offline (Result:Err "server unavailable"))
(console:log answer:tag answer:value)
(console:log offline:tag offline:error)
```

That prints `Ok 42` and `Err server unavailable`. Read each
binding as **type, name, initializer**. The leading colon in
`(:Result :number :string)` introduces a type application. The
colon in `Result:Ok` selects a constructor from the owner.

Now change just the value inside `Ok`.

```lisp,skip
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(bind (:Result :number :string) answer (Result:Ok "42"))
```

The annotation tells the checker to expect a number, so the initializer
fails. An annotation checks the value. It performs no conversion.

### Which machine went offline?

The scale and the label printer at desk 4 report failures in exactly
the same way. If the printer goes offline, can the desk still weigh a
parcel?

```lisp,run
(type (Result T E) :constructors ((Ok :T value) (Err :E reason)))
(type ScaleError :constructors ((Offline :string station)))
(type PrinterError :constructors ((Offline :string station)))

(bind problem (ScaleError:Offline "desk 4"))
(bind (:Result :number :ScaleError) weight (Result:Err problem))

(console:log weight:reason:station)
(console:log (= problem weight:reason))
```

The program prints `desk 4` and then `true`. The second line tells us
something the first can't. The result carries the very same error value
we handed to `Err`.

Now change just `ScaleError:Offline` to `PrinterError:Offline` and
run `lykn check` again. The station, the field type and even the case
name are unchanged. The checker rejects the new argument to `Err`.
The printer can fail while the scale is working perfectly.

This is **nominal typing**. The declaration that supplied `Offline`
matters. `ScaleError` has no type parameters of its own, yet it can
fill the entire `E` slot in `Result`.

### Which T?

The two `T`s in `Option` and `Result` belong to different declarations.
They're as independent as the `x`s in two functions. Here's a slightly
nastier puzzle. Which field always has the type declared on the first line?

```lisp,run
(type T :constructors (Token))
(type (Box T) :constructors ((Wrap :T value)))
(type (Parcel A) :constructors ((Pack :T label :A contents)))
```

In `Box`, the nearest declaration of `T` is right there in `(Box T)`.
The type of `value` varies with the box. In `Parcel`, the only parameter
is `A`. The `:T` on `label` therefore names the family on the first line.
Every parcel has a label of that fixed type. Only its contents vary.
This rule of looking up a name where it was written is *lexical scope*.

Try renaming just the binder in `(Box T)` to `U`. The file still checks,
but the meaning changes. Now `value` has the fixed type `T` too. To keep
the original meaning, change the field to `:U` in the same edit.

### One step at a time

```lisp,run
(type (List T)
  :constructors
  (Nil
   (Cons :T head (:List :T) tail)))
```

Imagine taking a weight off the front of a list of weights. What's left?
Another list of weights. That's why the tail repeats `:T` unchanged.
The compiler can check this *regular recursion* by comparing the
arguments with the original slots. It never has to unroll the list.
Changing the argument on the way round, swapping two slots or making
two families depend on one another falls outside this rule.

### A type can come from two paths

A request handler has two normal ways to finish. `Ok` carries a
number when a weight was recorded. `Err` carries a string when the
lookup failed.

```lisp,run
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(bind recorded (= 1 1))
(bind reply
  (if recorded
    (Result:Ok 42)
    (Result:Err "weight unavailable")))
(console:log reply:tag)
```

The two sides provide different clues. `Ok` fills the success slot
and `Err` fills the error slot. Together the branches give `reply`
the type `(:Result :number :string)`. Make `recorded` false to
see the `Err` case.

If the second branch throws, its message belongs to an exception.
That branch supplies no result. The initializer has the same missing
error type as a lone `Result:Ok 42`. A complete typed binding can
still supply that type.

### Give both match arms an expected result

A shipping desk can get a weight or a reason for failure. The match
selects a case, and the surrounding binding specifies the whole
result type. The success arm supplies a number and the failure arm
supplies a string. Try changing `Choice:Good` to `Choice:Bad` in the
binding for `choice`.

```lisp,run
(type Choice :constructors (Good Bad))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(bind choice Choice:Good)
(bind (:Result :number :string) reply
  (match choice
    (Choice:Good (Result:Ok 42))
    (Choice:Bad (Result:Err "weight unavailable"))))

(console:log
  (match reply
    ((Result:Ok grams) (template grams " g"))
    ((Result:Err reason) reason)))
```

This prints `42 g`. With `choice` set to `Choice:Bad`, it prints
`weight unavailable`. The expected `(:Result :number :string)`
flows into each normal arm. Both slots describe the same result type
even though each constructor carries only one of them.

What if the failure arm returns a number? This version is rejected
because the error slot expects a string.

```lisp,compile-fail
(type Choice :constructors (Good Bad))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(bind choice Choice:Good)
(bind (:Result :number :string) reply
  (match choice
    (Choice:Good (Result:Ok 42))
    (Choice:Bad (Result:Err 9))))
```

Use `(Result:Err "weight unavailable")` for that arm. A throwing
arm supplies no normal result and contributes no type argument.

### Pass the expected type inside

A parcel inspection can itself find no measurement. A successful
response can carry an empty value. The success argument of `Result`
is itself a complete type.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(bind (:Result (:Option :number) :string) reply
  (Result:Ok Option:None))
(console:log reply:tag)
```

The annotation gives the outer `Ok` an expected success type.
Following it inward gives `Option:None` the expected type
`(:Option :number)`. The error slot, `:string`, belongs to
`Result`. The empty option answers a question about a number.

### A local function can supply context too

A measurement function promises an option of a number. The return
annotation supplies that type even when its body returns the empty case.
A typed parameter can do the same job at a direct call.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))

(func missing-weight
  :args ()
  :returns (:Option :number)
  :body Option:None)

(func show-status
  :args ((:Option :number) reading)
  :body (console:log reading:tag))

(bind missing (missing-weight))
(console:log missing:tag)
(show-status Option:None)
```

Both lines print `None`. In the first function, the expected type
flows from `:returns` into the body. In the call to `show-status`,
it flows from the parameter into the argument. Try replacing the last
argument with `(Option:Some "unknown")`. The call supplies a string
where the parameter requires a number.

### Which slot changes?

The scale reports a number of grams. The shipping label needs text.
If the scale is offline, we already have the message we want. Would
you make the label printer handle both cases every time?

```lisp,run
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(func (map-result A B E)
  :args ((:Result :A :E) result
         (:function (:A) :B) transform)
  :returns (:Result :B :E)
  :body
  (match result
    ((Result:Ok value) (Result:Ok (transform value)))
    ((Result:Err problem) (Result:Err problem))))

(bind (:Result :number :string) reading (Result:Ok 42))
(bind (:Result :string :string) label
  (map-result reading (fn (:number grams) (template grams " g"))))

(console:log
  (match label
    ((Result:Ok text) text)
    ((Result:Err problem) problem)))
```

This prints `42 g`. Trace the three letters through the definition.
`A` is what the scale gave us. The callback takes that number and
produces `B`, the text. Now put a finger on every `E` in the signature.
The error travels from the input to the output without ever visiting
the callback.

Try `(Result:Err "offline")` in place of `(Result:Ok 42)`. The program
prints `offline`. Leave it that way and change the callback parameter
to `:string grams`. Would that make any difference at run time?

The callback would never run. Yet the compiler rejects the call.
The first argument says that a successful reading carries a number.
The callback says it accepts a string. Both claims have to agree
before we can use this function with *any* reading of that type.
Restore `:number grams` to keep that promise.

When a step can itself fail, its callback returns another result.
An `and-then` helper can pass that result along directly, provided the
two steps agree on the error type. If one device gives you an error
code and the other gives you a message, convert the code explicitly
before joining the steps. The example `examples/surface/result-pipeline.lykn`
in the language repository does this with a local `map-error` function.

[Chapter 14](../../part3/chapter14/4-interop-spectrum.html) starts
one step earlier. How do we know the scale actually gave us a number?

### A fixed case field can hold a changing reading

Two questions can share one empty case. A present reading raises a
different question. Can a caller replace the object that `Some` holds,
and can it change that object through another reference?

Save this program as `reading.lykn`. Here the measurement inside
`Option` is itself a Lykn case.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))
(type (Reading T) :constructors ((Recorded :T grams)))

(bind measurement (Reading:Recorded 0))
(bind (:Option (:Reading :number)) recorded (Option:Some measurement))
(bind (:Option :number) missing-weight Option:None)
(bind (:Option :string) missing-customer Option:None)

(bind replacement (Reading:Recorded 17))
(bind (:Option (:Reading :number)) updated (Option:Some replacement))
(console:log (= missing-weight missing-customer))
(console:log (Reflect:set recorded "value" replacement))
(console:log (Reflect:set measurement "grams" 23))
(console:log recorded:value:grams updated:value:grams)
```

Run `lykn run reading.lykn`. Predict the two weights before you look.

```text
true
false
false
0 17
```

Both applications of `None` share one singleton. The two writes fail
for separate reasons. `Option:Some` freezes the field holding the
reading. `Reading:Recorded` freezes the field holding the number.
Constructing a new reading and a new option gives us 17 grams while
the original still reads zero.

Try replacing the first `Reflect:set` call with `(set! recorded:value replacement)`.
The compiler can trace the field to its constructor and reject the
write. Now [try an ordinary object inside a case](../../part3/chapter14/4-interop-spectrum.html#frozen-outer-reading).
Its contents can still change. [Chapter 16](../../part3/chapter16/6-module-design.html#frozen-case-module-boundary)
shows what a caller in a separate module sees.

### A copied tag still needs a fallback

A shallow copy carries visible fields such as `tag` and `value`.
The qualified pattern also checks that the case came from its defining
constructor. Try the same match with an original case and a shallow copy.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))

(func describe :args (:any input) :body
  (match input
    ((Option:Some value) (template "some " value))
    (Option:None "none")
    (_ "outside value")))

(bind original (Option:Some 7))
(console:log (describe original))
(console:log (describe (Object:assign (obj) original)))
```

Both producers print `some 7` and then `outside value`. If you want to
use an outside object's fields, capture and validate them before making
a new case. [Chapter 14's boundary example](../../part3/chapter14/4-interop-spectrum.html#validate-captured-reading)
shows checks that run even when generated assertions are stripped.
The [applied version](../../part3/chapter14/4-interop-spectrum.html#rebuild-applied-reading)
uses the captured number to construct an `Option<number>`.

### Put a concrete result to work

Here's a runnable, concrete `Result` for a shipping desk. Try both inputs.

```lisp,run
(type Result :constructors ((Ok :number value) (Err :string error)))

(func weigh
  :args (:number grams)
  :returns :Result
  :body (if (< grams 0) (Result:Err "check the scale") (Result:Ok grams)))

(for-of grams #a(0 -1)
  (console:log
    (match (weigh grams)
      ((Result:Ok n) (template n " g"))
      ((Result:Err reason) reason))))
```

The desk prints `0 g` and then `check the scale`. We anticipated a bad
reading and gave the caller a way to respond. An unexpected exception
still propagates. We haven't caught every programming error and blamed
the scales.

And the missing customer? The question tells us whether we were looking
for a customer or a weight. A type parameter lets us write that down
even in the case that carries no value.

<a id="applied-result-match"></a>

### Match an applied result locally

Give the result a number on success and a string on failure. The `Reading`
type also keeps absence distinct from a failed read. Each local has a proved
application, so a match arm can pass its payload to a consumer with the
corresponding concrete parameter type.

```lisp,run
(type (Reading T E)
  :constructors
  ((Recorded :T grams)
   Missing
   (Failed :E reason)))

(func show-grams
  :args (:number grams)
  :returns :string
  :body (template grams " g"))
(func show-reason
  :args (:string reason)
  :returns :string
  :body reason)

(bind (:Reading :number :string) zero (Reading:Recorded 0))
(bind (:Reading :number :string) absent Reading:Missing)
(bind (:Reading :number :string) failed (Reading:Failed "scale unreadable"))

(console:log
  (match zero
    ((Reading:Recorded amount) (show-grams amount))
    (Reading:Missing "no measurement")
    ((Reading:Failed reason) (show-reason reason))))
(console:log
  (match absent
    ((Reading:Recorded amount) (show-grams amount))
    (Reading:Missing "no measurement")
    ((Reading:Failed reason) (show-reason reason))))
(console:log
  (match failed
    ((Reading:Recorded amount) (show-grams amount))
    (Reading:Missing "no measurement")
    ((Reading:Failed reason) (show-reason reason))))

(func implicit-reading :args ((:Reading :number :string) sample) :body
  (match sample
    ((Reading:Recorded amount) (show-grams amount))
    (Reading:Missing "no measurement")
    ((Reading:Failed reason) (show-reason reason))))
(func explicit-reading :args ((:Reading :number :string) sample) :returns :number :body
  (do
    (bind label "before explicit return")
    (return
      (match sample
        ((Reading:Recorded amount) amount)
        (Reading:Missing 0)
        ((Reading:Failed reason) 0)))))
(console:log (implicit-reading (Reading:Recorded 0)))
(console:log "before explicit return" (explicit-reading (Reading:Recorded 0)))
```

Output:

```text
0 g
no measurement
scale unreadable
0 g
before explicit return 0
```

Zero is a measurement. `Missing` says there was no measurement, while
`Failed` records why the measurement could not be read. The selected `amount`
has type `number`; the selected `reason` has type `string`.

The compiler still needs the whole declared family when the local's owner and
application are proved. Leaving out `Missing` is a compile-time error, even
when this particular local is `Recorded`:

```lisp,compile-fail
(type (Reading T E) :constructors ((Recorded :T grams) Missing (Failed :E reason)))
(bind (:Reading :number :string) zero (Reading:Recorded 0))
(match zero
  ((Reading:Recorded amount) amount)
  ((Reading:Failed reason) reason))
```

It also rejects a concrete payload at a consumer with the wrong type:

```lisp,compile-fail
(type (Reading T E) :constructors ((Recorded :T grams) Missing (Failed :E reason)))
(func show-reason :args (:string reason) :returns :string :body reason)
(bind (:Reading :number :string) zero (Reading:Recorded 0))
(match zero
  ((Reading:Recorded amount) (show-reason amount))
  (Reading:Missing "no measurement")
  ((Reading:Failed reason) reason))
```

Pass `amount` to `show-grams` instead; keep `show-reason` for the string
payload from `Failed`. The selected arm carries the concrete type argument to
its consumer, and a value from outside needs its own proof before it can carry
that concrete type.

### Match through the nested result

<a id="nested-applied-result"></a>

A reading can also come from a request. The outer `Result` tells you whether
the request succeeded. On success, the inner `Option` tells you whether a
measurement was recorded. A measured zero is data, `None` is a successful
lookup with no measurement, and `Err` is a failed request.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))

(func show-grams :args (:number grams) :returns :string
  :body (template grams " g"))
(func show-problem :args (:string problem) :returns :string
  :body (template "failed: " problem))

(bind (:Result (:Option :number) :string) zero
  (Result:Ok (Option:Some 0)))
(bind (:Result (:Option :number) :string) absent
  (Result:Ok Option:None))
(bind (:Result (:Option :number) :string) failed
  (Result:Err "scale unavailable"))

(console:log
  (match zero
    ((Result:Ok (Option:Some grams)) (show-grams grams))
    ((Result:Ok Option:None) "no measurement")
    ((Result:Err problem) (show-problem problem))))
(console:log
  (match absent
    ((Result:Ok (Option:Some grams)) (show-grams grams))
    ((Result:Ok Option:None) "no measurement")
    ((Result:Err problem) (show-problem problem))))
(console:log
  (match failed
    ((Result:Ok (Option:Some grams)) (show-grams grams))
    ((Result:Ok Option:None) "no measurement")
    ((Result:Err problem) (show-problem problem))))
```

Running the three matches produces this output.

```text
0 g
no measurement
failed: scale unavailable
```

The outer type application gives `Result:Ok` the success type
`(:Option :number)`. The inner `Some` therefore gives `grams` the concrete type
`:number`; the `Err` field has type `:string`. Both constructors at both
levels are written with their owners. The matches list the full declared
family, even though each local value was made from just one path. An unguarded
`(Result:Ok value)` row could cover either `Option` outcome without inspecting
the field. Once the pattern destructures that field, its `Option` cases must
also be covered.

Omit the nested `None` row and the compiler reports the missing inner case:

```lisp,compile-fail
(type (Option T) :constructors ((Some :T value) None))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(bind (:Result (:Option :number) :string) zero
  (Result:Ok (Option:Some 0)))
(match zero
  ((Result:Ok (Option:Some grams)) grams)
  ((Result:Err problem) problem))
```

Native `lykn check` reports that the match is missing
`Result:Ok -> Option:None`. Restore `(Result:Ok Option:None)` to make the
match exhaustive. The match handles both outer `Result` variants, but has only
covered `Option:Some` within `Ok`.

The nested payload keeps its applied type at a consumer inside the selected
arm. Passing it to a consumer for the wrong type is a compile-time error:

```lisp,compile-fail
(type (Option T) :constructors ((Some :T value) None))
(type (Result T E) :constructors ((Ok :T value) (Err :E error)))
(func show-problem :args (:string problem) :returns :string :body problem)
(bind (:Result (:Option :number) :string) zero
  (Result:Ok (Option:Some 0)))
(match zero
  ((Result:Ok (Option:Some grams)) (show-problem grams))
  ((Result:Ok Option:None) "no measurement")
  ((Result:Err problem) (show-problem problem)))
```

Use a number consumer for `grams` and keep the string consumer for `problem`.
The diagnostic identifies the mismatch between the captured `:number` and
the expected `:string`. The capture gets its type from a checked local
construction. For an open host value, keep an explicit fallback and check
the payload before relying on its type.
