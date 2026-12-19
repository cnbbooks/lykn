## Macro Expansion

The three-pass pipeline (DD-13):

### Pass 0: Import

Scan for `import-macros` declarations. Resolve the referenced modules and
register the selected macros under their local names. A selection can rename
a macro with `(alias original local)`. The older `as` spelling also works.

### Pass 1: Define

Register and compile local macro definitions before expanding calls. A
definition can therefore be used earlier in the module than it appears.

### Pass 2: Expand

Walk the forms recursively. Expand a macro call and continue expanding the
result when it introduces further calls. Expansion continues to a fixed point
within the expansion limits, which protect against runaway macros.

### How Macros Execute

The native compiler can compile macro bodies to JavaScript and evaluate them
with `new Function()` synchronously. Surface macro implementations also run
through the surface evaluator, with their own module identity and helpers.
Expansion produces source forms for the later compilation phases.

### User-Defined Macros

```lisp
(macro unless (test (rest body))
  `(if (not ,test) (block ,@body)))
```

The macro receives s-expression arguments and returns an s-expression
expansion. Quasiquote, unquote and splicing build the template.

### Expansion and async context

An expansion can contain `await`. The expanded expression must be in an
async callable body or at module level, just like a directly written `await`.
The macro does not implicitly mark the surrounding function async.

```lisp
(macro wait-for (value) `(await ,value))
(async (func answer :args () :body (wait-for (Promise:resolve 41))))
(console:log (await (answer)))
```

This prints `41`. Calling `wait-for` inside an ordinary function instead
produces the synchronous-callable diagnostic. Using it directly in a parameter
default produces the formal-initializer diagnostic. See Chapter 17 for the
execution-context rules.

### Share a macro between two files

Save this producer as `measure.lykn`. Its `secret` macro stays private.
The explicit export makes `increment` available to consumers.

```lisp,skip
(macro secret () `99)
(export (macro increment (value) `(+ ,value 1)))
```

Save the consumer beside it as `main.lykn`. The local spelling
`math:increment` names the selected macro itself. No runtime `math`
namespace is created.

```lisp,skip
(import-macros "./measure.lykn" ((alias increment math:increment)))
(console:log (math:increment 41))
```

These fences need the two-file context and are marked to skip the isolated
fence check. From that directory, run

```sh
lykn compile main.lykn -o main.js
lykn run main.lykn
```

The generated call is `console.log(41 + 1);` and the program prints
`42`. A request for `secret` from the consumer is rejected because this
producer explicitly exports its public macro. Other local and imported
macros remain private.

For compatibility, the native compiler also accepts local macros from
legacy modules with no explicit macro exports. The public compiler path
requires explicit exports for those names. Use explicit exports for portable
code. File-backed macro imports are unavailable in the browser adapter.

### A library with named options

An opt-in macro can interpret keyword/value pairs during expansion. The
`@lykn/named-options` helper accepts a schema of required expressions and
finite literal choices. Each library declares its own names and defaults.
Ordinary function calls still use their usual argument rules.

Here is a small example. The macro returns an array containing the
caller’s expression and the selected format spelling. The expression
remains unevaluated until the generated program runs.

Save this as `lib/shape-probe/deno.json` in a source workspace.

```json
{"name":"@lykn/shape-probe","version":"0.0.0","exports":"./mod.lykn","lykn":{"kind":"macro-module","macroEntry":"mod.lykn"}}
```

Save this as `lib/shape-probe/mod.lykn`.

```lisp,skip
(surface-macros "macros.js")
```

Save this as `lib/shape-probe/macros.lykn`.

```lisp,skip
(import "../named-options/mod.js" (required choice parse-options))

(func preview :args (:array raw) :returns :object :body
  (bind schema #a((required "value") (choice "format" #a("text" "bytes") "text")))
  (bind parsed (parse-options raw schema "preview"))
  (obj :type "list" :values
    #a((obj :type "atom" :value "array")
       (parsed:values:get "value")
       (obj :type "string" :value (parsed:values:get "format")))))

(macroEnv:set "preview" (fn ((rest :any raw)) (preview raw)))
```

Save this as `companion-workspace.json` at the workspace root.

```json
{"license":"Apache-2.0","workspace":["./lib/named-options","./lib/shape-probe"]}
```

Save the consumer as `consumer.lykn` at the same root.

```lisp,skip
(import-macros "./target/delivery/current/shape-probe/mod.lykn" ((alias preview inspect)))
(console:log (JSON:stringify (inspect :value (+ 40 2))))
(console:log (JSON:stringify (inspect :format :bytes :value 7)))
```

The workspace needs the accepted `lib/named-options` source package and
the project’s `LICENSE`. Use the opt-in companion producer with the
approved local compiler and native esbuild. Here `SOURCE` is the Lykn
source checkout, `WORK` is the canonical absolute workspace path, and
the tool variables contain the approved paths and SHA-256 values.

```sh
cp -R "$SOURCE/lib/named-options" "$WORK/lib/named-options"
cp "$SOURCE/LICENSE" "$WORK/LICENSE"
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  "$SOURCE/lib/companion-producer/produce.lykn" -- \
  "$WORK" delivery "$COMPILER" "$COMPILER_SHA256" ee3ee6e42f984605b121e0e45bed2694ef76b463 \
  "$ESBUILD" "$ESBUILD_SHA256" ea453bf687c8e5cf3c5f11aae372c5ca33be0c98 \
  darwin/aarch64 companion-workspace.json
cd "$WORK"
"$COMPILER" compile consumer.lykn -o consumer.js
```

The platform and source identities must match the tools supplied. The
consumer prints `[42,"text"]` and `[7,"bytes"]`. Its generated code
contains the expressions and strings without an import of the helper.
An unknown option, a duplicate key, or a dynamic format such as
`:format (get settings 0)` is rejected during expansion. The parser
exposes supplied key order and the original expression nodes so a library
can preserve evaluation order when it generates multiple expressions.
