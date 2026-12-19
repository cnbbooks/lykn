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
