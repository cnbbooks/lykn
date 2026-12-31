## The Surface: Where Safety Lives

The surface is the Department of Functional Safety. Its job is to make it difficult to write dangerous code and easy to write correct code. It accomplishes this by having opinions — strong, specific opinions — about how programs should be structured.

### The Functional Commitment

Surface bindings are immutable. A single `bind` names one value in the surrounding scope; grouped `bind` introduces related names there in sequence. Surface `let` groups related local bindings around a body and returns its final form. Use `bind` when later sibling forms need the name, `let` when the names only support one computation, and a `cell` when a referenced value must change over time.

<a id="local-computation-and-javascript-variable"></a>

### Sidebar: A local computation and a JavaScript variable

Surface `let` gives several related immutable names a private lexical body. Here the local `count` shadows the outer one only inside that body; the final form is the result.

```lisp
(import "@lykn/consl" consl)

(bind count 10)
(consl:log-lines #a((let (count (+ count 1)) count) count))
;; stdout: 11, 10
```

`(kernel:let ...)` instead creates JavaScript's reassignable `let` in its enclosing JavaScript block:

```lisp
(import "@lykn/consl" consl)

(kernel:let count 10)
(kernel:++ count)
(consl:log count)  ;; stdout: 11
```

Both forms obey lexical scope: surface `let` limits its names to its body; the kernel declaration remains in its enclosing JavaScript block. Use `cell` when ordinary surface code needs explicit state:

```lisp
(import "@lykn/consl" consl)

(bind count (cell 10))
(swap! count (fn (:number n) (+ n 1)))
(consl:log (express count))  ;; stdout: 11
```

An immutable binding fixes its reference, not the contents of a referenced object. JavaScript interoperation can still mutate properties:

```lisp
(import "@lykn/consl" consl)

(bind scores #a(98 87))
(bind original scores)
(scores:push 100)
(consl:log (= original scores) original:length)  ;; stdout: true 3
```

We chose the Lisp name `let` because overloading `bind` for a local body would collide with its existing declaration patterns, including destructuring. The name does overlap JavaScript's `let`; in surface code, the `kernel:` prefix makes the JavaScript declaration explicit.

### Mutation with cells

If you need mutation — and sometimes you do — the surface provides `cell`: a controlled, explicit container.

```lisp
(import "@lykn/consl" consl)

(bind counter (cell 0))
(swap! counter (=> (n) (+ n 1)))
(consl:log (express counter))  ;; → 1
```

```javascript
import consl from "@lykn/consl";

const counter = {value: 0};
counter.value = ((n) => n + 1)(counter.value);
consl.log(counter.value);
```

The `!` in `swap!` is a naming convention for cell operations that update state. It makes these calls visible at a glance. A function's spelling does not guarantee that it is pure: user-defined functions and JavaScript interoperation can have effects regardless of their names.

### Type Annotations

Surface functions require type annotations on all parameters:

```lisp
(func greet
  :args (:string name)
  :returns :string
  :body (+ "Hello, " name "!"))
```

```javascript
function greet(name) {
  if (typeof name !== "string")
    throw new TypeError(
      "greet: arg 'name' expected string, got " + typeof name);
  const result__gensym0 = "Hello, " + name + "!";
  if (typeof result__gensym0 !== "string")
    throw new TypeError(
      "greet: return value expected string, got "
      + typeof result__gensym0);
  return result__gensym0;
}
```

The annotations compile to runtime `typeof` checks in development. Pass `--strip-assertions` and they vanish for production. The surface compiler *requires* these annotations — a bare `(func greet :args (name) ...)` without a type keyword is a compile error. `:any` is the explicit opt-out, because even opting out should be a conscious decision.

### Algebraic Data Types and Pattern Matching

This is what the kernel *cannot* do. The surface provides `type` for defining algebraic data types and `match` for exhaustive pattern matching:

```lisp
(type Shape
  :constructors
  ((Circle :number radius)
   (Rect :number width :number height)
   Point))

(func describe
  :args (:any shape)
  :returns :string
  :body (match shape
    ((Shape:Circle r) (+ "circle with radius " r))
    ((Shape:Rect w h) (+ w "×" h " rectangle"))
    (Shape:Point "a point")
    (_ (do (throw (new Error "describe: value is outside Shape"))))))
```

The `type` form defines three cases: the fielded constructors `Circle` and
`Rect`, plus the zero-field singleton value `Point`. The fielded constructors
compile to functions that return tagged objects, such as
`{ tag: "Circle", radius: 5 }`. `Point` is already a tagged value and is
written without a call. The `match` form checks the owner and case and
extracts the relevant fields.

The `:constructors` list groups the alternatives. Each fielded case has
its own parentheses inside that list. Use ordinary parentheses for these
groups. Reader literals such as `#a(1 2)` and `#o((name "Ada"))` create
array and object values and can also appear in supported patterns.

Here `shape` is an explicit `:any` input, so callers can pass values outside
`Shape`. The unguarded fallback makes that policy part of the source. For a
fresh, proved local ADT value, the compiler checks that every declared variant
is covered. The kernel has no concept of that closed-family proof and would
happily emit a switch statement with a missing case. The surface catches
missing declared cases before the kernel sees the code.

### The Surface Form Vocabulary

Nine forms constitute the core of the surface language:

| Form | Purpose | Kernel expansion |
|---|---|---|
| `bind` | Immutable binding | `const` |
| `let` | Scoped immutable bindings and body | nested lexical bindings |
| `func` | Named function with contracts | `function` + type checks |
| `fn` / `lambda` | Anonymous function | `=>` or `lambda` + type checks |
| `type` | Algebraic data type | Constructor functions |
| `match` | Exhaustive pattern matching | `if` chain |
| `obj` | Object with keywords | `object` with grouped pairs |
| `cell` | Mutable container | `{ value: x }` |
| `macro` | User-defined syntax | Expansion-time transform |

Nine forms and a macro system. That's the surface language. Everything else — `assoc`, `dissoc`, `conj`, threading macros, `if-let`, `when-let` — is built from these primitives or provided as standard macros. The same Lisp insight, applied one more time: a small set of primitives, composed through macros, can express everything.
