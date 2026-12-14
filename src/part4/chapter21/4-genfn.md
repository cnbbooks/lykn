## `genfn`: Anonymous Generators

`genfn` is to `genfunc` what `fn` is to `func` — an anonymous generator with positional typed parameters.

```lisp
(import "@lykn/consl" consl)
;; Zero-arg generator
(bind gen (genfn () (yield 1) (yield 2) (yield 3)))

(for-of n (gen)
  (consl:log n))     ;; 1, 2, 3
```

The compiled JavaScript below includes both the generator factory and the consumer loop.

```javascript
import consl from "@lykn/consl";

const gen = function*() {
  yield 1;
  yield 2;
  yield 3;
}
;
for (const n of gen()) {
  consl.log(n);
}
```

### With Typed Parameters

```lisp
(import "@lykn/consl" consl)
(bind range (genfn (:number start :number end)
  (for (let i start) (< i end) (+= i 1)
    (yield i))))

(for-of n (range 0 5)
  (consl:log n))
```

The compiled JavaScript below includes both the generator factory and the consumer loop.

```javascript
const lyknIntrinsicNumberIsNaN0 = Number.isNaN;
const lyknIntrinsicTypeError0 = TypeError;
import consl from "@lykn/consl";

const range = function*(start, end) {
  if (typeof start !== "number" || lyknIntrinsicNumberIsNaN0(start)) {
    throw new lyknIntrinsicTypeError0("anonymous: arg 'start' expected number, got " + typeof start);
  }
  if (typeof end !== "number" || lyknIntrinsicNumberIsNaN0(end)) {
    throw new lyknIntrinsicTypeError0("anonymous: arg 'end' expected number, got " + typeof end);
  }
  for (let i = start; i < end; i += 1) {
    yield i;
  }
}
;
for (const n of range(0, 5)) {
  consl.log(n);
}
```

### With `:yields`

```lisp
(import "@lykn/consl" consl)
(bind doubler (genfn (:number x) :yields :number
  (yield (* x 2))
  (yield (* x 3))))

(for-of n (doubler 5)
  (consl:log n))     ;; 10, 15
```

Per-yield type checks work the same as in `genfunc` — the yielded value is validated before being produced.

### When to Use `genfn`

`genfn` is useful when passing a generator as a value — to a higher-order function, as an argument, or stored in a data structure. For most named generators, prefer `genfunc` — the name appears in stack traces and error messages.
