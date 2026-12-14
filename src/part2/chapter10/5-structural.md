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

(bind response (obj :ok true :data 7))
(match response
  ((obj :ok true :data value) (consl:log value))
  (_ (consl:log "other")))
```

The match stays at module level so its clauses and diagnostics are easy to see.
With the response above, it logs `7`. Changing only the `response` value gives
these results:

| `response` value | Output |
| --- | --- |
| `(obj :ok true :data 7)` | `7` |
| `(obj :ok true)` | `other` |
| `null` | `other` |

The fallback handles values whose shape does not match, including an object
without `:data` and `null`.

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
that fallback body. For example, `(_ (throw (new Error "unexpected response")))`
chooses to throw when no pattern matches. The `throw` is an action inside the
fallback arm; it is not a different fallback pattern.

The current checker does not yet require a fallback for every structural-only
match. This complete match still compiles, even though an object missing `data`
or `null` reaches no clause:

```lisp
(import "@lykn/consl" consl)

(bind response (obj :ok true))
(match response
  ((obj :ok true :data value) (consl:log value)))
```

At runtime, the missing-key input throws `match: no matching pattern`. Replacing
the binding with `null` has the same result. Add `_` when the value can be an
open shape, even though this compiler version does not enforce that choice.
