## The Three Compilation Phases

The native prepare-source path resolves configured imports and expands macros
before analysis. Macro imports, definition registration and expansion precede
these phases. The surface analyzer then runs three phases.

### Phase 1: Collection

Build the type registry and function signatures.

- Scan `type` definitions to register constructors, fields, field types, and
  blessed-type metadata.
- Scan `func` signatures to register arities, type keywords, and multi-clause
  dispatch signatures.
- Register built-in `Option` and `Result` metadata for analysis. This registry
  metadata makes their types and constructors known to the checker; it is not
  an implicit runtime import or a mandatory `lykn/core` module.

### Phase 2: Analysis

Check the collected source information before emission.

**Match coverage**: the native checker can prove a closed local ADT family when
it can follow a qualified value from its constructor to the match subject. The
strict JavaScript `lykn(source)` analyzer follows the same bounded rule, though
it uses different analysis machinery.
Supported immutable bindings and aliases, qualified zero-field values, and
normal alternatives from the same owner can preserve that origin. A payload
write keeps the known owner and case, but it does not prove the payload still
has its declared type. An unrelated call does not erase an independent local
origin. Passing the subject to an opaque call, returning it without a proved
local origin, or capturing it for deferred work leaves that value outside this
proof. Storing it in a mutable cell expires the alias proof, and a later cell
read does not establish a local constructor origin. A fresh qualified
constructor can establish a new origin after the payload has been checked.
Unknown or mixed-owner alternatives also leave the subject outside this proof.
For a proved owner, the checker requires the complete family in unguarded rows,
including siblings not selected by the current value. This does not promise
recursive coverage for arbitrary nested payloads or open subjects. Chapter
10.7 explains these origin boundaries with runnable examples.

**Function overlap**: for multi-clause `func` definitions, check whether two
clauses accept overlapping inputs. This is another consumer of the pattern
analysis machinery.

**Scope tracking**: track bindings introduced by `bind`, `func`, `fn`,
destructuring, loops, and `try`/`catch`. Report unused bindings and undefined
references according to the existing analysis rules.

Constructor patterns can inform existing root-match diagnostics, but they do
not prove which value is being matched. The closed-family check instead follows
the subject's local producer and typed owner/case identity.

### Phase 3: Emission

Transform the analyzed surface AST into kernel forms.

- `func` becomes functions with type checks, contracts, and dispatch chains.
- `bind` becomes a `const`, with a type check when annotated.
- `fn` becomes an arrow function with its applicable checks.
- `type` becomes constructor functions with field validation.
- `match` becomes branches, using an IIFE in value position.
- `cell` becomes an object, and threading forms become nested calls or IIFEs.
- `--strip-assertions` removes runtime type checks and contracts; it does not
  skip static analysis.

For a function result that can throw, emission preserves the abrupt
statement and emits checks on surviving normal returns. A match may
therefore return a value from one arm and throw from another. Cleanup in
`finally` settles before return checks run.

```lisp
(func checked :args (:any error) :returns :object
  :body (throw error))
(bind original (new Error "stop"))
(try (checked original)
  (catch caught (if (not (= caught original)) (throw caught))))
```

The emitted kernel forms feed the JavaScript compiler or Rust code generator.
They are implementation stages in the compiler, not separate workflows for
ordinary Lykn users.
