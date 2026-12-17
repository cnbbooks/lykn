## Exception Handling

JavaScript reports errors through exceptions. Lykn supports `throw`, `try`,
`catch` and `finally`. In a function result position, a throw remains a
statement and unwinds to the caller. A matching value arm can still return
normally when another arm throws.

### `throw`

```lisp
(throw (new Error "something went wrong"))
(throw (new TypeError "expected a number"))
```

```javascript
throw new Error("something went wrong");
throw new TypeError("expected a number");
```

Always throw `Error` instances — not strings, not numbers, not objects. `Error` provides a stack trace; a thrown string does not.

```lisp
(func inspect :args (:any value) :returns :number
  :body (match value
    ((obj :code code) code)
    (_ (throw (new Error "inspect: unexpected value")))))
(bind code (inspect (obj :code 7)))
(try
  (inspect null)
  (catch caught
    (if (not (= caught:message "inspect: unexpected value")) (throw caught))))
```

### `try` / `catch` / `finally`

```lisp
(import "@lykn/consl" consl)

(try
  (bind data (parse-json input))
  (process data)
  (catch e
    (consl:error "Parse failed:" e:message))
  (finally
    (cleanup)))
```

```javascript
import consl from "@lykn/consl";

try {
  const data = parseJson(input);
  process(data);
} catch (e) {
  consl.error("Parse failed:", e.message);
} finally {
  cleanup();
}
```

`catch` binds the error to a name (`e`). `finally` runs regardless of whether an error occurred. Both are optional, but you need at least one.

In a function's result tail, the last protected or catch expression supplies
the result. Earlier guards are statements and may omit the else branch.
Cleanup expressions in `finally` are statements too. The guard below throws
on the rejected path, and the catch supplies `false`.

```lisp
(func guard-in-try
  :args (:boolean ok)
  :returns :boolean
  :body
  (try
    (if (not ok) (throw (new Error "Rejected")))
    true
    (catch error false)))
(bind accepted (guard-in-try true))
(bind rejected (guard-in-try false))
```

A guard inside a binding initializer still supplies a value and needs both
branches, even when the binding occurs inside a try.

```lisp,compile-fail
(func invalid :body
  (try
    (bind value (if true 7))
    value
    (catch error 0)))
```

### Error Chaining

ES2022's `cause` property lets you wrap errors with context:

```lisp
(try
  (bind config (load-config path))
  (catch e
    (throw (new Error
      (template "Failed to load config from " path)
      (obj :cause e)))))
```

The inner error is preserved as `e.cause`. This produces error chains that show both *what* failed and *why* — invaluable in production debugging.

### Error Types

JavaScript provides a hierarchy of error classes:

| Type | When to use |
|---|---|
| `Error` | General-purpose errors |
| `TypeError` | Wrong type (also used by Lykn's type checks) |
| `RangeError` | Value out of range |
| `SyntaxError` | Malformed input |
| `ReferenceError` | Undefined variable (rarely thrown manually) |

Lykn doesn't add custom error classes; its contract checks use the standard `Error` and `TypeError` constructors. A separate console package is optional when examples need logging.

### Never Empty Catches

```lisp
(import "@lykn/consl" consl)

;; BAD — swallows the error silently
(try
  (risky-operation)
  (catch e))

;; GOOD — handle, rethrow, or both
(try
  (risky-operation)
  (catch e
    (consl:error "Operation failed:" e:message)
    (throw e)))
```

An empty `catch` is a bug waiting to happen. If you catch an error, do something with it.

### The Functional Alternative

Exceptions are for *unexpected* failures — bugs, network errors, resource exhaustion. For *expected* failures — "user not found," "invalid input," "file doesn't exist" — Lykn offers a different pattern: `Result` types.

```lisp
;; Preview — covered fully in Ch 10
(type Result
  (Ok :any value)
  (Err :string message))

(func find-user
  :args (:string id)
  :returns :any
  :body (if (users:has id)
          (Result:Ok (users:get id))
          (Result:Err "user not found")))
```

A `Result` is a value, not a control-flow disruption. `Result` owns these
qualified constructors in this source unit; another module cannot infer that
owner from the case names. A later match can prove coverage when its subject
provides the native analyzer's local-family evidence. Exceptions unwind the
stack; `Result` values flow through normal returns. The complete matching
lesson is in [Chapter 10](../chapter10/8-option-result.md).

The guidance: exceptions for bugs (things that shouldn't happen), `Result` for expected failures (things that might happen). This is a Rust pattern that Lykn adopts — not the only way, but the Lykn way.
