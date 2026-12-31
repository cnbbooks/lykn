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
  (try (Ok (JSON:parse input))
    (catch e (Err e:message))))
```

Parsing JSON is a classic "expected failure" — invalid input is a data condition, not a bug. The `Result` pattern from Chapter 10 handles it cleanly.

### `JSON:stringify`

```lisp
;; Basic
(bind json (JSON:stringify data))

;; Pretty-printed (2-space indent)
(bind pretty (JSON:stringify data null 2))
```

### What JSON Supports

Strings, numbers, booleans, `null`, arrays, and objects with string keys. In objects, `undefined`, functions and symbols are omitted; in arrays they become `null`. `Date` objects normally serialize through `toJSON`. `BigInt` values and circular references throw unless explicitly handled.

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

Lykn's `type` constructors produce tagged objects: `{ tag: "Ok", value: 42 }`. These serialize to JSON naturally — no custom `toJSON` needed. `obj` with keywords produces clean JSON-friendly objects too. The surface language's conventions align with JSON out of the box.

### Increment a JSON file

After staging the optional filesystem companion as described in
[File System Access](../../part6/chapter28/3-file-system.html), the source
checkout's `examples/surface/increment-json-sync.lykn` reads a source
object, validates its finite numeric `n`, increments it and writes a
separate destination. Other keys are preserved. Use distinct paths.
Validation and parsing finish before the destination is written.

The complete synchronous example follows. Its import resolves relative
to the file in `examples/surface`.

```lisp,skip
(import-macros
  "../../target/fs/current/fs/mod.lykn"
  ((alias read-file fs:read-file) (alias write-file fs:write-file)))
(exports increment-json)

(func increment-json
  :args (:string source-path :string destination-path)
  :returns :string
  :body
    (try
      (bind raw (fs:read-file :path source-path :mode :sync))
      (bind document (JSON:parse raw))
      (if (or (= document null) (!= (js:typeof document) "object")
              (Array:is-array document) (not (Number:is-finite document:n)))
        (throw (new Error "Expected a JSON object with a finite numeric n")))
      (bind next-n (+ document:n 1))
      (if
        (not (Number:is-finite next-n))
        (throw (new Error "Incremented n is not finite")))
      (bind updated (assoc document :n next-n))
      (bind output (JSON:stringify updated null 2))
      (fs:write-file :path destination-path :data output :mode :sync)
      destination-path
      (catch err
        (throw (new Error
          (template
            "Could not increment JSON from "
            source-path
            " to "
            destination-path
            ": "
            err)
          (obj :cause err))))))

(if (= Deno:args:length 2)
  (console:log (increment-json (get Deno:args 0) (get Deno:args 1))))
```

The async version uses the same validation and keeps the write's
`:data` expression before `:path`. The macro preserves that evaluation
order and awaits the host operation in the async caller.

```lisp,skip
(import-macros
  "../../target/fs/current/fs/mod.lykn"
  ((alias read-file fs:read-file) (alias write-file fs:write-file)))
(exports increment-json)

(async
  (func increment-json
    :args (:string source-path :string destination-path)
    :returns :string
    :body
      (try
        (bind raw (fs:read-file :path source-path))
        (bind document (JSON:parse raw))
        (if (or (= document null) (!= (js:typeof document) "object")
                (Array:is-array document) (not (Number:is-finite document:n)))
          (throw (new Error "Expected a JSON object with a finite numeric n")))
        (bind next-n (+ document:n 1))
        (if
          (not (Number:is-finite next-n))
          (throw (new Error "Incremented n is not finite")))
        (bind updated (assoc document :n next-n))
        (bind output (JSON:stringify updated null 2))
        (fs:write-file :data output :path destination-path)
        destination-path
        (catch err
          (throw (new Error
            (template
              "Could not increment JSON from "
              source-path
              " to "
              destination-path
              ": "
              err)
            (obj :cause err)))))))

(if (= Deno:args:length 2)
  (console:log (await (increment-json (get Deno:args 0) (get Deno:args 1)))))
```

With `SOURCE` and `DESTINATION` set to distinct absolute file paths,
run either example from the source checkout.

```sh
"$COMPILER" run --no-prompt --cached-only --allow-read="$SOURCE" --allow-write="$DESTINATION" \
  examples/surface/increment-json-sync.lykn -- "$SOURCE" "$DESTINATION"
"$COMPILER" run --no-prompt --cached-only --allow-read="$SOURCE" --allow-write="$DESTINATION" \
  examples/surface/increment-json-async.lykn -- "$SOURCE" "$DESTINATION"
```

For input `{"n": 41, "label": "sample"}`, the destination contains
`n` equal to 42 and the original label. A missing file, invalid JSON
or an invalid `n` fails before writing. The example wraps the error with
both paths and retains the original error as `cause`. A write failure
can occur after validation and has no extra atomicity guarantee.
