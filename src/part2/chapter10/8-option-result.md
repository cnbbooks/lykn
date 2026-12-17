## `Option` and `Result`: Local Data Types

`Option` and `Result` are useful family names, not built-in runtime
constructors. Declare the family in each source unit that constructs or matches
its values. The optional Result package remains a separate project; these
examples need no implicit import.

### `Option` Replaces Nullable Values

```lisp
(type Option (Some :any value) None)

(func find-user
  :args (:string id)
  :returns :any
  :body
  (if (= id "0") (Option:Some 0) Option:None))

(bind result (find-user "0"))
(match result
  ((Option:Some user) user)
  (Option:None null)
  (_ "outside Option"))
```

The caller must handle both cases:

```lisp
(type Option (Some :any value) None)

(match (Option:Some 0)
  ((Option:Some user) (console:log "found" user))
  (Option:None (console:log "not found")))
```

No truthiness ambiguity. `(Option:Some 0)` is a valid value; zero is not
absence. The `Option:None` case is the only case in this local family that
means "no value." An open input still needs a fallback.

For the native missing-case diagnostic, omitting the `Option:None` row from
that complete local match gives this source and report:

```text
(type Option (Some :any value) None)
(match (Option:Some 7) ((Option:Some value) value))

non-exhaustive match: missing 'None'
```

This was checked with native `lykn check`. Public JavaScript and browser
compilation do not promise the same closed-family diagnostic; the native
analysis route and its scope are described in
[Chapter 33 §§4,6](../../part7/chapter33/4-three-phases.md).

### `Result` Replaces Try/Catch for Expected Failures

```lisp
(type Result (Ok :number value) (Err :string message))

(func parse-port
  :args (:string input)
  :returns :any
  :body
  (bind port (Number input))
  (if (Number:is-NaN port)
    (Result:Err "not a number")
    (Result:Ok port)))

(func report-port
  :args (:string input)
  :returns :void
  :body
  (match (parse-port input)
  ((Result:Ok port) (console:log "port:" port))
  ((Result:Err message) (console:log "error:" message))
  (_ (console:log "outside Result"))))

(report-port "8080")
(report-port "not a number")
```
```text
port: 8080
error: not a number
```

No catch-everything problem. `Ok` means the operation succeeded. `Err` means it failed in an expected way. If something *unexpected* happens — a bug, a null dereference, resource exhaustion — that's still an exception. `Result` is for failures you can enumerate; exceptions are for failures you can't.

### The Distinction

**Exceptions** are for *unexpected* failures — bugs, runtime errors, resource exhaustion. They unwind the stack. They're caught by `try`/`catch`. You don't enumerate them because you can't predict them.

**`Result`** is for *expected* failures — invalid input, file not found, authentication failed. They flow through normal returns. You handle them with `match`. You enumerate them because they're part of the function's contract.

This is a Rust pattern that Lykn adopts. It's a design opinion, not a universal truth. But it pays off: when `Result` handles the expected cases, `try`/`catch` only catches genuine bugs — and catching bugs is what `try`/`catch` was designed for.

### Local Families and Coverage

The compiler recognizes the family declared in the source unit. For a fresh
local constructor subject, omitting a declared case produces a missing-case
diagnostic; a match on an open input needs an explicit fallback. There is no
special prelude diagnostic or ambient owner for the names `Option` and
`Result`.

The exact diagnostic depends on the subject and compiler route. For example,
the native missing-case report for the fresh `Option:Some` subject in this
chapter names the missing `None` case; [Section 10.7](7-exhaustiveness.md)
shows the bounded coverage rule and an open-input fallback.

For quick `Option`/`Result` unwrapping without a full `match`, see `if-let` and `when-let` in Chapter 13.
