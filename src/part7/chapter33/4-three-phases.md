## The Three Compilation Phases

The native prepare-source path resolves configured imports and expands macros
before analysis. The surface analyzer then runs three phases.

### Phase 1: Collection

Build the type registry and function signatures.

- Scan `type` definitions to register constructors, fields, field types, and
  blessed-type metadata.
- Scan `func` signatures to register arities, type keywords, and multi-clause
  dispatch signatures.
- Register compatibility `Option` and `Result` metadata for analysis where
  the checker needs it. This metadata is not a source-level local owner, does
  not create `Some`/`None`/`Ok`/`Err` bindings, and does not install a runtime
  prelude or mandatory `lykn/core` module.

### Phase 2: Analysis

Check the collected source information before emission.

**Match coverage**: the native checker can prove a closed local ADT family
when the subject is a fresh fielded constructor call and the compiler can
resolve its owner and cases. It then checks all unguarded rows against that
family. Other root matches retain the existing checks; this proof does not
promise recursive coverage for every nested expression or arbitrary subject.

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
- `type` establishes a local owner namespace and qualified case values or
  functions with field validation.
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
