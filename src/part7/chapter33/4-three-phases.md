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
- An activated nominal `type`—requested by `(exports (type Name))` or used
  through qualified ADT forms—becomes an owner token, a namespace, and its
  case values or constructor functions. Legacy flat cases keep their existing
  emission. The nominal declaration initializes the module; an application
  such as `(Outcome:Accepted (announce))` becomes an ordinary call in the
  emitted JavaScript.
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

### Declarations and Applications

An ADT declaration describes a type, while a call to one of its fielded cases
is an application in your program. The compiler emits JavaScript to initialize
the declared owner and its cases. That compiler-generated setup is distinct
from the calls and effects you write around it.

In a Lykn project directory, save this producer as `producer.lykn`:

```lisp
(type Spare UniqueUnusedCase)
(type Outcome Empty (Accepted :number value))
(exports (type Spare) (type Outcome) ready)

(func announce :args () :returns :number
  :body (console:log "argument-effect") 7)

(console:log "module-effect")
(Outcome:Accepted (announce))
(bind ready "consumer-result")
```

The case application constructs a value, but nothing uses that value. Its
argument still runs. So does the producer's module initialization when another
module imports it. Save this consumer beside the producer in the same project
as `consumer.lykn`:

```lisp
(import "./producer.js" (ready))
(console:log ready)
```

Compile both files, then run the consumer:

```sh
lykn compile producer.lykn -o producer.js
lykn compile consumer.lykn -o consumer.js
lykn run consumer.js
```

The output is:

```text
module-effect
argument-effect
consumer-result
```

The declaration setup appears in the emitted producer JavaScript; the case
call appears as `Outcome.Accepted(announce())`. The compiler does not mark
that setup as removable in this release. A bundler sees generated JavaScript,
not the source-level distinction between a `type` declaration and an
application. In the measured esbuild 0.27.4 ESM bundle that imported only
`ready`, the unused `Spare` case remained, and the output kept the same three
lines. Named imports alone therefore do not remove this initialization or
effects reachable while the module and application run.
