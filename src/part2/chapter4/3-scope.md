## Lexical Scope

`bind` names values in the surrounding scope. One `bind` introduces one name; a grouped `bind` introduces several names there in sequence. Surface `let` gives related names a smaller lexical scope: its bindings are visible in its body and nowhere after it. All three choices create immutable bindings. Their visibility follows where they appear in the source, not when or how the code executes. Choose a surrounding binding when later sibling forms need the name; choose `let` when the names are only inputs to one body result.

### Block Scope

A `bind` is visible only within the block where it's declared. A `let` name is visible only in that form's body. A block is any pair of braces in the compiled output — an `if` body, a `for` body, a function body, or a scoped `let` computation:

```lisp
(import "@lykn/consl" consl)
(bind x 10)

(if (> x 5)
  (block
    (bind y 20)
    (consl:log (+ x y)))    ;; y is visible here → 30
  (block
    (consl:log y)))          ;; y is NOT visible here → error
```

The compiled JavaScript:

```javascript
import consl from "@lykn/consl";

const x = 10;
if (x > 5) {
  const y = 20;
  consl.log(x + y);
} else {
  consl.log(y);             // ReferenceError: y is not defined
}
```

This is exactly how `const` works in JavaScript. No surprises, no special Lykn behavior.

### Lexical Scope

Inner scopes can see outer bindings. Outer scopes cannot see inner bindings. Initializers in a grouped `bind` or a `let` run from left to right: each can see the enclosing scope and names introduced by earlier pairs, but not a later name. The current name becomes visible after its initializer, so it cannot refer to itself there. If an outer binding has the same name, that outer name remains visible in the initializer. A grouped `bind` leaves each introduced name available to following sibling forms; a `let` confines its names to its body. This is lexical scoping, and it's the same in Lykn, JavaScript, Scheme, and virtually every modern language.

```lisp
(import "@lykn/consl" consl)
(bind greeting "Hello")

(bind message
  (let (subject "World"
        salutation (template "Hello, " subject "!"))
    salutation))
(consl:log message)  ;; → "Hello, World!"

(func greet
  :args (:string name)
  :returns :string
  :body (template greeting ", " name "!"))

(greet "World")  ;; → "Hello, World!" — greeting is visible inside greet
```

### Closures

A function captures the bindings from its enclosing scope. This captured environment travels with the function wherever it goes:

```lisp
(import "@lykn/consl" consl)
(func make-greeter
  :args (:string prefix)
  :returns :function
  :body (fn (:string name) (template prefix ", " name "!")))

(bind hello (make-greeter "Hello"))
(bind howdy (make-greeter "Howdy"))

(consl:log-lines-with
  (fn (:function step) (step))
  #a(
    (fn () (hello "World"))
    (fn () (howdy "Partner"))))
```

`hello` and `howdy` are closures. Each one remembers the `prefix` it was created with. This is the mechanism that makes functional programming work — functions carry their context with them, which means they can be passed around, stored in data structures, and called later, and they'll still know what `prefix` means.

Closures get their full treatment in Chapter 7 (Functions). A closure captures the binding visible where it is created. Surface `bind` and `let` bindings cannot be reassigned, so their captured values remain stable. A captured cell can change explicitly, and a captured object reference can still expose mutable properties. In JavaScript, a closure over JavaScript `let` can also observe later reassignment; that is the kernel form's behavior, not surface `let`'s.

### No Hoisting

Surface bindings are sequential. A `let` initializer runs before its own target is introduced, then the next initializer can see that target. The name is not visible to its own initializer unless an outer binding of that name exists; in that case the initializer reads the outer binding.

In JavaScript, `var` is hoisted (the name exists from the start of the function, initialized to `undefined`). JavaScript `let` and `const` have the temporal dead zone — the name exists from the start of the block but accessing it before the declaration throws a `ReferenceError`. Surface forms preserve source order and lexical scope rather than hoisting declarations.

If you use kernel forms directly (`const`, `let`), you get JavaScript's native scoping behavior, including the temporal dead zone. Surface `let` is an immutable local computation; `(kernel:let ...)` is a JavaScript declaration with JavaScript's rules.
