## `func`: Named Functions

`func` is Lykn's primary function form. It uses keyword-labeled clauses — `:args`, `:returns`, `:body` — that make the function's contract visible at a glance.

### The Basics

```lisp
(func add
  :args (:number a :number b)
  :returns :number
  :body (+ a b))
```

```javascript
function add(a, b) {
  if (typeof a !== "number" || Number.isNaN(a))
    throw new TypeError(
      "add: arg 'a' expected number, got " + typeof a);

  if (typeof b !== "number" || Number.isNaN(b))
    throw new TypeError(
      "add: arg 'b' expected number, got " + typeof b);

  const result__gensym0 = a + b;
  if (typeof result__gensym0 !== "number" || Number.isNaN(result__gensym0))
    throw new TypeError(
      "add: return value expected number, got " + typeof result__gensym0);

  return result__gensym0;
}
```

With `--strip-assertions`:

```javascript
function add(a, b) {
  return a + b;
}
```

### The Clause Structure

Every `func` has a name, followed by keyword-labeled clauses:

**`:args`** lists the typed parameters. Every parameter requires a type keyword. `:any` is the explicit opt-out for untyped parameters. Bare symbols — `(func add :args (a b) ...)` — are a compile error.

**`:returns`** declares the return type. For an ordinary typed result, the compiler emits a `return` statement on the last body expression and checks that value. `:returns :void` explicitly suppresses the last-expression return. Without `:returns`, a single-clause `func` returns its last body expression.

**`:body`** contains all remaining expressions. Everything after `:body` is the function body. In a single-clause `func`, the final expression is returned unless `:returns :void` requests no return. Earlier expressions run as statements:

```lisp
(import "@lykn/consl" consl)
(func greet-and-log
  :args (:string name)
  :returns :string
  :body
  (consl:log (template "Greeting " name))
  (template "Hello, " name "!"))
```

The following JavaScript display is abridged; generated parameter checks and helper aliases are omitted, while the implicit return is shown.

```javascript
import consl from "@lykn/consl";

function greetAndLog(name) {
  // ... type checks ...
  consl.log(`Greeting ${name}`);
  return `Hello, ${name}!`;
}
```

### Void Functions

An unannotated single-clause `func` returns its last body expression:

```lisp
(import "@lykn/consl" consl)
(func log-message
  :args (:string msg)
  :body (consl:log msg))
```

The following JavaScript display is abridged; generated parameter checks and helper aliases are omitted.

```javascript
import consl from "@lykn/consl";

function logMessage(msg) {
  // ... type check ...
  return consl.log(msg);
}
```

`consl.log` returns `undefined`, so this example's function result is
`undefined`. Add `:returns :void` when the function should have no
last-expression return; the compiler then emits no `return` statement.

### camelCase

The function name follows the standard conversion: `log-message` becomes `logMessage`, `get-user-by-id` becomes `getUserById`. You write lisp-case; the output is idiomatic JavaScript.

### A Preview

In Chapter 8, we'll see how `func` supports multiple clauses with different arities and types — Erlang-style dispatch on arguments — and contracts with `:pre`/`:post` for runtime validation. For now, single-clause `func` covers the vast majority of functions you'll write.
