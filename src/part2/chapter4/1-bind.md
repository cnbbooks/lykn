## `bind`: Naming Values That Belong Here

Most values need a name in the surrounding scope. Lykn uses `bind` for that job. When several related names belong only to one computation, surface `let` gives them a smaller lexical home. Both forms create immutable bindings; `let` also keeps its body and local names together.
See [the `let` sidebar in the surface overview](../../part1/chapter2/3-the-surface.md#sidebar-a-local-computation-and-a-javascript-variable) for the comparison with `kernel:let`, cells, and object references.

### The Basics

```lisp
(bind name "Duncan")
(bind age 42)
(bind active true)
(bind scores #a(98 87 92 100))
```

```javascript
const name = "Duncan";
const age = 42;
const active = true;
const scores = [98, 87, 92, 100];
```

`bind` compiles to `const`. The binding is immutable — once `name` is `"Duncan"`, it stays `"Duncan"`. If you later write `(bind name "Someone Else")` in the same scope, the compiler will object, and it will be right to do so.

### Three Ways to Choose a Binding Scope

<a id="choosing-bind-or-let"></a>

Choose by asking where each name needs to live. These three versions calculate the same invoice total, `44`:

#### One value in the surrounding scope

Use a single `bind` when one name is needed by later forms. The calculation can stay in its initializer:

```lisp
(import "@lykn/consl" consl)
(bind invoice-total (+ 40 (* 40 0.1)))
(consl:log invoice-total)  ;; → 44
```

#### Related values in the surrounding scope

Use grouped `bind` when several related names should be available to subsequent sibling forms. Its binding list is flat and sequential: each name is followed by its initializer, and later initializers can use earlier names.

```lisp
(import "@lykn/consl" consl)
(bind subtotal 40
      tax-rate 0.1
      tax (* subtotal tax-rate)
      invoice-total (+ subtotal tax))
(consl:log subtotal tax invoice-total)  ;; → 40 4 44
```

The flat pairs appear in source order: `subtotal`, `tax-rate`, `tax`, then `invoice-total`. The `tax` initializer can use the earlier `subtotal` and `tax-rate`; the later log uses `subtotal`, `tax`, and `invoice-total`. Those three are needed by the following sibling form, so they belong in the surrounding scope. Grouping keeps their related declarations together.

#### Related values in one computation

Use surface `let` when the related names are only ingredients for one result. Its sequential bindings are private to the body, and the final body form supplies the result. An outer `bind` can give that result the name later forms need:

```lisp
(import "@lykn/consl" consl)
(bind invoice-total
  (let (subtotal 40
        tax-rate 0.1
        tax (* subtotal tax-rate))
    (+ subtotal tax)))
(consl:log invoice-total)  ;; → 44
```

Only `invoice-total` is introduced in the surrounding scope; `subtotal`, `tax-rate`, and `tax` live inside the `let` body. Grouped `bind` and `let` both initialize left to right, but their names have different lifetimes.

Single and grouped `bind` declarations, as well as `let`, accept the existing destructuring patterns and type annotations. Here an array pattern introduces two local names, and a typed local names the final calculation. The last body form supplies the result:

```lisp
(import "@lykn/consl" consl)
(bind pair #a(7 35))
(consl:log
  (let ((array subtotal fee) pair
        :number total (+ subtotal fee))
    total))  ;; → 42
```

A typed entry uses `:type name initializer`, as in `(let (:number count 42) count)`. Initializers run once from left to right. Each one can see the enclosing scope and earlier local bindings, but a binding cannot see itself in its own initializer. An outer binding with the same name remains visible there.

An algebraic data type (ADT) names a set of cases, and each case may have its
own fields. `Delivery` is an ADT with a `Collected` case and a `Shipped` case.
See [matching on an ADT](../../part2/chapter10/6-match-expression.md) for
the match details.

An immutable binding can carry the identity of a locally constructed value
through several names:

```lisp
(import "@lykn/consl" consl)

(type Delivery
  :constructors
  ((Collected :string parcel-code)
   (Shipped :string parcel-code)))

(bind parcel-code "PKG-2048"
      original (Delivery:Shipped parcel-code))
(bind named original)

(let (local named
      selected local)
  (consl:log
    (match selected
      ((Delivery:Collected code) (template "Collected: " code))
      ((Delivery:Shipped code) (template "Shipped: " code)))))
```

The output is `Shipped: PKG-2048`. The grouped bindings run in order, so
`original` can use `parcel-code`. The later `named` binding refers to the same
delivery, and `let` carries it through two local names. This parcel is
shipped, while the compiler checks that the match names every case declared
by `Delivery`.

### Type Annotations

For literal values — strings, numbers, booleans — the type is self-evident, and no annotation is needed. For non-literal initializers, a type annotation enforces the expected type at runtime:

```lisp
;; Literals — type is obvious, annotation optional
(bind name "Duncan")
(bind count 42)

;; Non-literals — annotation generates a runtime check
(bind :number result (parse-float input))
(bind :string greeting (template "Hello, " name))
```

```javascript
const result = parseFloat(input);
if (typeof result !== "number" || Number.isNaN(result))
  throw new TypeError(
    "bind: binding 'result' expected number, got " + typeof result);

const greeting = `Hello, ${name}`;
if (typeof greeting !== "string")
  throw new TypeError(
    "bind: binding 'greeting' expected string, got " + typeof greeting);
```

The type keyword (`:number`, `:string`, `:boolean`, etc.) sits between `bind` and the name. The compiler is smart about when to check: if the initializer is a literal whose type is obvious — `42` is a number, `"hello"` is a string — no runtime check is emitted. If the types are *incompatible* — `(bind :number name "hello")` — it's a compile error. For non-literal initializers, the check fires at runtime. Pass `--strip-assertions` and all checks vanish for production.

### What `bind` Is Not

`bind` and surface `let` are not mutable variable declarations. They create *bindings* — names attached to values for their lexical lifetime. The distinction changes how you think about your program: instead of "what is `x` now?" you ask "what value does this binding name?"

This is the functional commitment described in Chapter 2: surface bindings are immutable. If you need a value that changes over time, use a `cell` — a controlled, explicit mutable container. Cells are their own concept, with their own chapter (Ch 13). The kernel escape is available for JavaScript interoperation, as the next section explains.
