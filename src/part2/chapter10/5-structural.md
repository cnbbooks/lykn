## Structural Matching on Plain Objects

Not every value comes from a Lykn `type`. Some APIs provide host objects, such
as Fetch `Response` values and DOM events; objects parsed from JSON are ordinary
data objects. When a value exposes the properties a branch needs, a structural
pattern can describe them with `obj` and keyword-value pairs.

### A Response with a Fallback

`@lykn/consl` is the local source package for ordinary console output. Follow
the [pinned local package setup](https://github.com/lykn-lang/lykn/blob/7a5db68775731931c081119860bc5557715a4cdc/lib/consl/README.md#local-package-resolution)
before running this module in a separate local consumer.

```lisp
(import "@lykn/consl" consl)

(func response-label :args (:any response) :returns :string
  :body (match response
    ((obj :ok true :data value) (template "data=" value))
    (_ "other")))

(consl:log (response-label (obj :ok true :data 7)))
(consl:log (response-label (obj :ok true)))
(consl:log (response-label null))
```

`response-label` has an explicit `:any` boundary, so its source match states
what happens for values outside the response shape. The calls log `data=7`,
`other`, and `other` in order.

| `response` value | Output |
| --- | --- |
| `(obj :ok true :data 7)` | `data=7` |
| `(obj :ok true)` | `other` |
| `null` | `other` |

The fallback handles a value for which no clause is selected. It does not
catch errors from property reads, guards, or a selected clause body.

**Keywords are property names; their values are patterns.** In
`(obj :ok true :data value)`, `:ok` and `:data` name properties. The pattern
requires `ok` to equal `true`, requires `data` to be present, and binds that
property's value to `value`.

Nested structural patterns describe a nested shape. For example, this match
looks for `body.users` and binds the nested property:

```lisp
(import "@lykn/consl" consl)

(bind response (obj :body (obj :users #a("Ada" "Grace"))))
(match response
  ((obj :body (obj :users users)) (consl:log users))
  (_ (consl:log "no users")))
```

`consl:log` prints the `users` array as `[ "Ada", "Grace" ]`.

An earlier `_` also covers the object value. The later structural arm is
genuinely unreachable, and `lykn compile` reports the warning on that arm:

```lisp
(import "@lykn/consl" consl)

(match (obj :ok true :data 7)
  (_ (consl:log "first"))
  ((obj :ok true :data value) (consl:log value)))
```

The diagnostic is `warning: unreachable match clause`, and the program logs
`first`.

### Why Keep the Fallback?

Structural patterns describe open data. The compiler cannot enumerate every
object shape an API might return, so an unconditional `_` makes the program's
choice explicit. You can return a value, log a message, or throw an error from
that fallback body. A source `throw` belongs in the fallback arm body. Wrap it
in `do` to keep it as a value in this position, as in
`(_ (do (throw (new Error "unexpected response"))))`. This body throws when
no pattern matches.

The rule applies when a match's whole subject is an ordinary `:any` parameter,
as in `(match response ...)`. It does not apply to the module-bound subject
below. That structural-only match still compiles. An object missing `data` or
`null` reaches no clause in this example.

```lisp
(import "@lykn/consl" consl)

(bind response (obj :ok true))
(match response
  ((obj :ok true :data value) (consl:log value)))
```

At runtime, the missing-key input throws `match: no matching pattern`. Replacing
the binding with `null` has the same result. Add `_` for an open module-bound
value because the compiler does not yet require one for this subject.

### Same Shape, Different Owner

An `obj` pattern selects visible data. A qualified pattern checks a local
owner. Validate the incoming fields before constructing a nominal `Label`:

```lisp
(type Label Missing (Text :string value))

(func reconstruct-label
  :args (:any input)
  :returns :any
  :body
  (if (and
        (and (!= input null) (= (typeof input) "object"))
        (= input:tag "Text")
        (Object:hasOwn input "value")
        (= (typeof input:value) "string"))
    (Label:Text input:value)
    Label:Missing))

(bind plain (obj :tag "Text" :value "hello"))
(match plain
  ((obj :tag "Text" :value text) (console:log "structural" text))
  (_ (console:log "other shape")))
(match plain
  ((Label:Text text) (console:log "nominal" text))
  (_ (console:log "outside Label")))
(match (reconstruct-label plain)
  ((Label:Text text) (console:log "rebuilt" text))
  (Label:Missing (console:log "invalid")))
```
```text
structural hello
outside Label
rebuilt hello
```

The first match is deliberately structural. Matching the same plain object
with `Label:Text` falls through; the validated constructor call restores local
membership. The complete nested JSON boundary is in [Chapter 14 §3](../../part3/chapter14/3-library-patterns.md).
