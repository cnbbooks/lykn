## Your First Program

Every programming book begins with Hello World. This tradition dates to Kernighan and Ritchie's *The C Programming Language* (1978) and has been observed faithfully ever since, in much the same way that christenings have been observed faithfully ever since someone decided that splashing water on an infant was an appropriate response to the miracle of new life. One does it because one does it. The infant — or, in this case, the programming language — is too new to object.

### Hello, World

Here is Hello World in Lykn:

```lisp
(import "@lykn/consl" consl)
(bind greeting "Hello, World!")
(consl:log greeting)
```

And here is what the compiler produces:

```javascript
import consl from "@lykn/consl";
const greeting = "Hello, World!";
consl.log(greeting);
```

Three lines in, three lines out. The first line imports Lykn's console
package under the local name `consl`. In the Lykn checkout, `project.json`
maps that bare package name to the built workspace module after `lykn build`.
Let's look at what each piece means.

At this revision `@lykn/consl` is a source package and is not published. From
the Lykn language checkout, run `lykn build` first; its `project.json` maps the
package name to `target/lykn/build/consl/mod.js`. A separate local consumer can
copy the package produced by `lykn dist` into its own ignored `target/` tree
and map `@lykn/consl` to that copied `mod.js` in `project.json`. Then run the
module with `lykn run --cached-only --no-prompt`. See Chapter 1, “Installing
Lykn,” section “Using the local `@lykn/consl` package” for the consumer mapping.

### What You Just Wrote

`(bind greeting "Hello, World!")` creates an immutable binding. The name `greeting` is bound to the string `"Hello, World!"` and cannot be reassigned. Under the hood, `bind` compiles to `const` — JavaScript's own immutable declaration. There is no `bind!`, no mutable variant, no way to later decide that `greeting` should be something else. If you want mutation, Lykn has a mechanism for that (`cell`), but it's explicit, deliberate, and wears a `!` suffix so you can see it coming. Chapter 4 covers bindings in detail.

When one calculation needs several temporary names, surface `let` can keep them local to that computation. Those bindings are immutable too; Chapter 4 shows how it fits alongside `bind`.

`(consl:log greeting)` calls the imported package's `log` member with
`greeting`. The package forwards to the host's native `console.log`, preserving
the native receiver and formatting behavior. The colon in `consl:log` is
Lykn's member access syntax — it compiles to a dot. Colons are used throughout
Lykn where JavaScript uses dots: `Math:floor`, `Array:is-array`,
`document:get-element-by-id`. The pattern is consistent and, once you've seen
it three times, invisible.

The parentheses are the function call. In Lykn, as in all Lisps, function application is written `(function arg1 arg2 ...)` — the operator comes first, followed by its arguments, all wrapped in parentheses. This is prefix notation, and it is the entirety of Lykn's syntax. There are no special cases, no operator precedence to memorize, no ambiguity about what is being called with what arguments. The parentheses *are* the grammar.

### Something With Teeth

Hello World establishes that the compiler works. Let's write something that shows *why* you'd use Lykn rather than plain JavaScript:

```lisp
(import "@lykn/consl" consl)
(func greet
  :args (:string name)
  :returns :string
  :body (+ "Hello, " name "!"))

(consl:log (greet "World"))
```

This compiles to:

```javascript
const lyknIntrinsicTypeError0 = TypeError;
import consl from "@lykn/consl";
function greet(name) {
  if (typeof name !== "string") {
    throw new lyknIntrinsicTypeError0("greet: arg 'name' expected string, got " + typeof name);
  }

  const result__gensym0 = "Hello, " + name + "!";
  if (typeof result__gensym0 !== "string") {
    throw new lyknIntrinsicTypeError0("greet: return value expected string, got " + typeof result__gensym0);
  }

  return result__gensym0;
}
consl.log(greet("World"));
```

The `:args (:string name)` annotation tells Lykn that `name` must be a string. The `:returns :string` annotation says the function must return one. The compiler turns these annotations into runtime `typeof` checks — if someone calls `greet(42)`, they get a clear `TypeError` with the function name, parameter name, expected type, and actual type. In production, pass `--strip-assertions` and the checks vanish, leaving behind nothing but the clean function.

This is the transaction at the heart of Lykn: you write s-expressions with type annotations and contracts; you get JavaScript that a careful human might have written, plus safety guarantees that a careful human would have forgotten by the third function.
