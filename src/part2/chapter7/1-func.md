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

### Where do the parentheses go?

Imagine you've just written `(double 21)`. You know how to call the
function. How much of that call should you copy into its definition?

It's tempting to put `(double n)` after `func`. Try checking this
deliberately broken definition in a file of its own.

```lisp,skip
(func (double n)
  :args (:number n)
  :returns :number
  :body (* 2 n))
```

The compiler expects a function name where it finds the list
`(double n)`. Look one line down. The `:args` clause already tells us
what to call the input and what kind of value it should hold. Leave
just the name after `func`.

```lisp,run
(func double
  :args (:number n)
  :returns :number
  :body (* 2 n))

(console:log (double 21))
```

This prints `42`. Read the two occurrences of `double` aloud. The first
names the operation. The second applies it to 21. Only the second needs
a pair of parentheses around the name and its argument.

### The Clause Structure

Every `func` has a name, followed by keyword-labeled clauses:

**`:args`** lists the typed parameters. Every parameter requires a type keyword. `:any` is the explicit opt-out for untyped parameters. Bare symbols — `(func add :args (a b) ...)` — are a compile error.

**`:returns`** declares the return type. For an ordinary typed result, the compiler emits a `return` statement on the last body expression and checks that value. `:returns :void` suppresses the implicit last-expression return and its return-type check. An explicit `(return value)` remains as written. Without `:returns`, a single-clause `func` returns its last body expression.

A function can also finish by throwing. The return type describes values
returned normally. Here the caller receives the same error object.

```lisp
(func rethrow :args (:any error) :returns :object :body (throw error))
(bind original (new Error "stop"))
(try
  (rethrow original)
  (catch caught
    (if (not (= caught original)) (throw (new Error "unexpected error")))))
```

**`:body`** contains all remaining expressions. Everything after `:body` is the function body. Earlier expressions run as statements:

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

`consl.log` returns `undefined` in this example. To see the effect of
`:returns :void` on a different final expression, run the module below.

Use the local `@lykn/consl` package described in Chapter 1, *Installing Lykn*,
and in the [`@lykn/consl` README's local-package instructions](https://github.com/lykn-lang/lykn/blob/425d4c2df79e53575da2cf8b1f9bf7b359b9fb95/lib/consl/README.md#local-package-resolution).

```lisp
(import "@lykn/consl" consl)

(func implicit-void :args () :returns :void
  :body 41)

(func explicit-void :args () :returns :void
  :body (return 42))

(consl:log (implicit-void) (explicit-void))
```

The module prints `undefined 42` in both checked and stripped builds.
The first function suppresses its implicit result. The second keeps its
explicit return value.

### camelCase

The function name follows the standard conversion: `log-message` becomes `logMessage`, `get-user-by-id` becomes `getUserById`. You write lisp-case; the output is idiomatic JavaScript.

### A Preview

In Chapter 8, we'll see how `func` supports multiple clauses with different arities and types — Erlang-style dispatch on arguments — and contracts with `:pre`/`:post` for runtime validation. For now, single-clause `func` covers the vast majority of functions you'll write.
