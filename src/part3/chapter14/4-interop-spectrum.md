## The Interop Spectrum

Not all code needs the same level of surface safety. A real Lykn project has a spectrum.

### Pure Surface

Data modeling, business logic, and algorithms. `type`, `match`, `func`, and
`bind` provide checks for values whose local origin the compiler can prove;
bindings are immutable. An object can still change through another alias, so
construction-time field checks are not a promise that its payload stays valid
forever. See [Chapter 10's bounded match check](../../part2/chapter10/7-exhaustiveness.html)
for the routes that preserve or lose a closed-family proof.

### Light Interop

Calling JS APIs with `fn` callbacks. Using colon syntax for method calls. Structural `match` on API responses. Still surface Lykn — just touching JS values that arrived from outside.

### Heavy Interop

Wrapping class-based libraries. DOM manipulation with direct property assignment. Framework integration requiring `this`. Kernel passthrough for classes, `js:bind` for method extraction, compound assignment operators for mutations.

### A reference can change through an alias

JavaScript passes object references to functions. `bind` prevents rebinding a
name. Whether the object can change depends on the value the producer made.
This example uses the ordinary writable producer. The function receives the
same `Reading` object as its caller and changes one payload field.

```lisp,run
(import "@lykn/consl" consl)

(type Reading
  (Value :number amount)
  Missing)

(func overwrite :args (:any data) :body
  (set! data:amount "changed"))
(func display :args (:number amount) :returns :string :body
  (template "value " amount))

(bind reading (Reading:Value 23))
(overwrite reading)

(try
  (consl:log
    (match reading
      ((Reading:Value amount) (display amount))
      (Reading:Missing "empty")
      (_ "not a Reading")))
  (catch problem (consl:log problem:message)))

(consl:log
  (match reading
    ((Reading:Value amount)
      (if (= (typeof amount) "number")
        (display amount)
        "invalid amount"))
    (Reading:Missing "empty")
    (_ "not a Reading")))
```

```text
display: arg 'amount' expected number, got string
invalid amount
```

Save this as `reading.lykn` in a project where `@lykn/consl` resolves. Compile
and run it in checked mode, then compile the same source with assertions
stripped:

```sh
lykn compile reading.lykn -o target/reading-checked.js
lykn run target/reading-checked.js
lykn compile reading.lykn --strip-assertions -o target/reading-stripped.js
lykn run target/reading-stripped.js
```

That is the checked output. The stripped run prints:

```text
value changed
invalid amount
```

The checked function call validates the payload when it reaches `display`.
Stripping removes that generated argument check, so the first match can pass
the string through. The later `typeof` branch is source code and remains in
both builds. It validates the payload before calling `display`; it does not
prove that an arbitrary object belongs to `Reading` or keep the object from
changing again. Include a fallback when a value may have come from an open
route.

### Try a frozen-outer reading

Save this program as `reading.lykn` in a Lykn project. For a standalone
experiment, create a scratch directory with a `project.json` containing
`{}` next to the source. The program stores a measurement object inside
a case. Before running it, consider which operation replaces a field of
the case and which operation changes the object in that field.

```lisp,run
(type Reading
  (Recorded :object measurement)
  Missing)

(bind measurement (obj :grams 0))
(bind reading (Reading:Recorded measurement))
(bind replacement (obj :grams 23))

(console:log "frozen" (Object:is-frozen reading))
(console:log "replaced" (Reflect:set reading "measurement" replacement))

(set! measurement:grams 17)
(bind current reading:measurement)
(console:log "case and shared grams" current:grams measurement:grams)

(bind rebuilt (Reading:Recorded replacement))
(bind rebuilt-measurement rebuilt:measurement)
(console:log "same case and rebuilt grams" (= reading rebuilt) rebuilt-measurement:grams)
```

Run `lykn run reading.lykn` with the ordinary producer. Replacing the
field succeeds, so updating the original measurement affects only the
reference you retained.

```text
frozen false
replaced true
case and shared grams 23 17
same case and rebuilt grams false 23
```

With a compiler that includes the private producer trial, compile the
same source to a separate scratch output. The producer selects
`Reading` by its defining declaration.

```sh
mkdir -p target/frozen-outer-trial
lykn compile reading.lykn --adt-producer-profile frozen-outer-v2 \
  --adt-producer-owner Reading > target/frozen-outer-trial/reading.mjs
lykn run target/frozen-outer-trial/reading.mjs
```

```text
frozen true
replaced false
case and shared grams 17 17
same case and rebuilt grams false 23
```

The case's field still holds the original measurement. Its `grams`
changes through the other reference. `Reflect:set` reports whether a
runtime assignment took effect. A direct Lykn write such as
`(set! reading:measurement replacement)` is a compile-time error when
the trial checker can trace `reading` to that frozen producer. Calling
`Reading:Recorded` with the replacement creates a new case for the new
measurement. The same outer freeze applies when runtime assertions are
stripped.

To follow a frozen case into a separate JavaScript or TypeScript module,
try [the exported producer experiment](../chapter16/6-module-design.html#a-frozen-case-crosses-a-module-boundary).
It compares the declaration's readonly field with the behavior of the
actual exported factory.

### Replace a reading without changing its aliases

Suppose a display still holds the original reading when a correction
arrives. Replacing the field in place would change what the display sees.
Construct the corrected case through the same owner and give the caller
the new value.

```lisp,run
(type Reading
  (Recorded :object measurement)
  Missing)

(func correct :args (:number grams) :returns :Reading :body
  (Reading:Recorded (obj :grams grams)))

(bind original (Reading:Recorded (obj :grams 17)))
(bind display original)
(bind corrected (correct 23))
(console:log display:measurement:grams corrected:measurement:grams)
```

The display still reads `17` and the new reading holds `23`. This works
with either producer setting. Here the correction also constructs a
fresh measurement. Reusing the old measurement would leave both
readings sharing the same mutable object.

<a id="validate-captured-reading"></a>

### Validate before reconstructing

JSON gives you JavaScript values, including objects and null. This example
first checks for a non-null object. It captures the `grams` property once,
checks for a number and rejects NaN, then constructs a fresh case. Zero
passes the test because the check examines its type.

```lisp,run
(type Reading (Recorded :number grams))

(func restore
  :args (:any host)
  :returns :string
  :body
  (if (and host (= (typeof host) "object"))
    (let (candidate host:grams)
      (if (and (= (typeof candidate) "number")
               (not (Number:isNaN candidate)))
        (let (:number grams candidate)
          (match (Reading:Recorded grams)
            ((Reading:Recorded checked) (template "recorded " checked))))
        "invalid measurement"))
    "invalid measurement"))

(bind zero-reading (JSON:parse "{\"grams\":0}"))
(bind invalid-reading (JSON:parse "{\"grams\":\"0\"}"))
(bind nan-reading (obj :grams (/ 0 0)))
(console:log (restore zero-reading))
(console:log (restore invalid-reading))
(console:log (restore nan-reading))
(console:log (restore (JSON:parse "null")))
```

Compile and run the same source with assertions on and stripped:

```sh
lykn compile reading.lykn -o target/reading-checked.mjs
lykn run target/reading-checked.mjs
lykn compile reading.lykn --strip-assertions -o target/reading-stripped.mjs
lykn run target/reading-stripped.mjs
```

Both runs print:

```text
recorded 0
invalid measurement
invalid measurement
invalid measurement
```

The explicit `typeof` and `Number:isNaN` checks remain when you strip
generated assertions. The checked build also adds a `:number` assertion
at the typed local. The source guard establishes the fact needed for this
construction in both builds. The original object stays as it was, and any
other alias still points to that original.

<a id="rebuild-applied-reading"></a>

### Rebuild an applied case

The same boundary can produce an `Option<number>`. Save this as a
standalone module. The `bind` captures one value from the object. The
successful branch uses that same value directly in `Option:Some`.

```lisp,run
(type (Option T) (Some :T value) None)

(func show-grams :args (:number grams) :returns :string :body
  (template grams " g"))

(bind host (JSON:parse "{\"grams\":0}"))
(bind candidate host:grams)
(bind (:Option :number) reading
  (if (and (= (js:typeof candidate) "number") (= candidate candidate))
    (Option:Some candidate)
    Option:None))

;; The host can change after we have captured its value.
(set! host:grams "changed")
(console:log
  (match reading
    ((Option:Some grams) (show-grams grams))
    (Option:None "invalid measurement")))
(console:log host:grams)
```

This prints `0 g` and then `changed`. Change the JSON number to the
string `"0"` and it prints `invalid measurement` and then `changed`.
NaN also goes to `None`. It is the JavaScript number that fails strict
equality with itself. The check accepts infinities. Use
`Number:isFinite` as well if the measurement must be finite.

The type and equality checks remain in stripped output. The compiler
uses them together for the direct payload in the successful branch.
Use `candidate` there so the constructor receives the value the guard
already checked. Reading `host:grams` again could return something
different. The new case holds the checked number while other names
that point to the host object still see that object's state. The write
in this example changes the host after the case has been constructed.

### What may the callback assume?

The scale is a JavaScript object. A callback that formats a number
can be very small once we've checked what the device sent. Here's
the [label printer from Chapter 10](../../part2/chapter10/8-option-result.html)
with the device attached.

```lisp,run
(type (Result T E) (Ok :T value) (Err :E error))

(func (map-result A B E)
  :args ((:Result :A :E) result
         (:function (:A) :B) transform)
  :returns (:Result :B :E)
  :body
  (match result
    ((Result:Ok value) (Result:Ok (transform value)))
    ((Result:Err problem) (Result:Err problem))))

(bind host (JSON:parse "{\"grams\":42}"))
(bind candidate host:grams)
(bind (:Result :number :string) reading
  (if (and (= (js:typeof candidate) "number") (= candidate candidate))
    (Result:Ok candidate)
    (Result:Err "invalid reading")))

(bind (:Result :string :string) label
  (map-result reading (fn (:number grams) (template grams " g"))))

(console:log
  (match label
    ((Result:Ok text) text)
    ((Result:Err problem) problem)))
```

Try changing the JSON to `{"grams":"42"}`. The label now reads
`invalid reading`. Why didn't the callback turn the string into
`42 g`? The check put the string on the failure path before the
callback got a chance to run.

Two different promises are at work. Our check examines a value
at run time. The type of `map-result` connects that checked number
to the input of the callback and carries the same error type through.
Writing `:number` on a callback can't validate a device. And knowing
what a callback returns tells us nothing about which other objects
it might change.

### Check an ordinary foreign result

Direct construction establishes an owner and its applied type in checked
Lykn. A verified imported helper can establish those facts at a checked
call. A foreign declaration describes an expected shape. A recognizable
tag, a runtime check or an erased type parameter alone cannot establish
the full source-backed owner and argument evidence.

Try the ordinary interop route in a fresh directory. Save the following
as `foreign.js`. Its result deliberately disagrees with the declaration.

```js
export function issue() {
  return { tag: "Issued", value: 42 };
}
```

The accompanying `foreign.d.ts` describes the intended API.

```ts
export function issue(): { tag: "Issued"; value: string } | { tag: "Pending" };
```

Save this as `consumer.lykn`. Capture the result and its payload once.
An accessor can return a different value on each read. The fallback
handles a missing result or an unexpected payload.

```lisp
(import "./foreign.js" (issue))
(bind candidate (issue))
(console:log
  (if (and (!= candidate null) (!= candidate undefined)
           (= candidate:tag "Issued"))
    (do
      (bind value candidate:value)
      (if (= (js:typeof value) "string") value "invalid receipt"))
    "invalid receipt"))
```

```sh
lykn compile consumer.lykn -o consumer.js
deno run --no-config consumer.js
```

The output is `invalid receipt`. Change the foreign value to a string
and run again. The check validates that field for this use. It grants
no nominal owner identity or general guarantee about future writes.

### The Principle

Push as much code as possible toward the pure surface end. Use interop for the boundary — the thin layer where Lykn meets the JS world. Keep the interior functional.

The boundary is visible in `js:` calls and kernel forms, but object references
can also pass through ordinary function calls and mutable cells. A code
reviewer should follow those references as well. For ADT matches, the compiler
keeps only the local owner evidence it can still establish; the payload needs
its own check after an outside write.

Imagine saving a reading, calling a handler, then returning the reading
you saved. A number is still the same number. A parcel object might
also be reachable through a name the handler captured. If it changed the parcel's
weight, what would your old check tell you about the new value?

Keep a checked number when that's what you need. If you need the
parcel as it stands after the call, read and check the field again.
A generic parameter such as `A` alone can't tell the compiler which
of those two situations you're in.
