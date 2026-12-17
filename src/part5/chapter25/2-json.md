## JSON

JavaScript Object Notation — the lingua franca of data exchange.

### `JSON:parse`

```lisp
(bind data (JSON:parse json-string))
```

Parses a JSON string into a JavaScript value. Throws `SyntaxError` on invalid input.

```lisp
(import "@lykn/consl" consl)
;; With error handling
(type Result (Ok :any value) (Err :string message))
(try
  (bind data (JSON:parse input))
  (process data)
  (catch e
    (consl:error "Invalid JSON:" e:message)))

;; Or with the Result pattern (Ch 10)
(func parse-json-safe
  :args (:string input)
  :returns :any
  :body
  (try (Result:Ok (JSON:parse input))
    (catch e (Result:Err e:message))))
```

This example declares a local Result family and uses its qualified
constructors. Parsing JSON is a classic "expected failure" — invalid input is
a data condition, not a bug. A separate module must establish its own family
or use an explicitly supported boundary.

### `JSON:stringify`

```lisp
;; Basic
(bind json (JSON:stringify data))

;; Pretty-printed (2-space indent)
(bind pretty (JSON:stringify data null 2))
```

### What JSON Supports

Strings, numbers, booleans, `null`, arrays, and objects (with string keys only). No `undefined`, no functions, no `Date` objects, no `Map`/`Set`, no symbols, no `BigInt`. Values that can't be serialized are silently dropped or converted to `null`.

### Reviver and Replacer

`JSON:parse` accepts a reviver function — transform values during parsing:

```lisp
(bind data (JSON:parse json-string
  (fn (:string key :any val)
    (if (and (= (typeof val) "string")
             (val:match (regex "^\\d{4}-\\d{2}-\\d{2}T")))
      (new Date val)
      val))))
```

`JSON:stringify` accepts a replacer — transform values during serialization.

### JSON and Lykn's Data Conventions

JSON stores visible fields, not the private owner identity of a local ADT.
After parsing, validate the incoming shape and reconstruct it with the local
qualified constructor before a qualified match. Plain `obj` values remain
appropriate for JSON-facing records. See the complete boundary example in
[Chapter 14 §3](../../part3/chapter14/3-library-patterns.md).
