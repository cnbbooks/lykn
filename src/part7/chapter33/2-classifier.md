## The Classifier

The classifier turns the reader's generic s-expression tree into a *typed* surface AST. It dispatches on the head symbol of each list:

```text
(func add ...)    → SurfaceForm::Func { name, clauses, ... }
(bind x 42)       → SurfaceForm::Bind { name, type_ann, value, ... }
(match opt ...)   → SurfaceForm::Match { target, clauses, ... }
(type Option :constructors (None)) → SurfaceForm::Type { name, constructors, ... }
(-> x (+ 3))     → SurfaceForm::ThreadFirst { initial, steps, ... }
```

If the head symbol isn't a known surface form, the classifier checks if it's a kernel form. A match produces `SurfaceForm::KernelPassthrough`, which retains the raw kernel structure for later handling and emission (Ch 14). Native validation still checks supported expression roles, and analysis tracks reads in supported positions such as standalone member atoms and `get` operands.

### Why Classify?

The reader's output is untyped — `bind`, `func`, `if`, and `console:log` are all atoms. The classifier adds structure. It knows that `func` has `:args`, `:returns`, `:pre`, `:post`, `:body` keywords. It parses typed parameter lists (including destructuring patterns from DD-25). It detects single-clause vs multi-clause dispatch.

Without classification, the emitter would have to re-parse every form from raw s-expressions. The classifier does it once, producing a strongly-typed Rust enum that the analysis and emission phases consume.

The native no-else validation follows the use of each expression. In a
function-tail try, protected and catch sequences can each supply a final
value. Their earlier forms, and all finally forms, are statements. A
conditional used as a binding initializer still needs an else branch.

```lisp
(func checked :args (:boolean ok) :returns :number :body
  (try
    (if (not ok) (throw (new Error "Rejected")))
    7
    (catch error 0)
    (finally (if true 99))))
(bind result (checked true))
```

```lisp,compile-fail
(func invalid :body
  (try (bind value (if true 7)) value (catch error 0)))
```
