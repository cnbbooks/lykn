## The Functional Alternative

The same problem, two solutions.

### With Classes

```lisp
(class Circle ()
  (constructor (r) (assign this:r r))
  (area () (return (* Math:PI this:r this:r))))

(class Rect ()
  (constructor (w h) (assign this:w w) (assign this:h h))
  (area () (return (* this:w this:h))))

(bind shapes #a((new Circle 5) (new Rect 3 4)))
(bind areas (shapes:map (fn (:any s) (s:area))))
```

### With `type` + `match`

```lisp
(type Shape
  (Circle :number radius)
  (Rect :number width :number height))

(func area
  :args (:any shape)
  :returns :number
  :body (match shape
    ((Shape:Circle r) (* Math:PI r r))
    ((Shape:Rect w h) (* w h))
    (_ (do (throw (new Error "area: value is outside Shape"))))))

(bind shapes #a((Shape:Circle 5) (Shape:Rect 3 4)))
(bind areas (shapes:map (fn (:any s) (area s))))
```

### The Comparison

The `type`/`match` version:
- No `this`, no `new`, no inheritance chain
- **Exhaustive local ADT matches** — the compiler checks declared variants when a fresh local value proves the subject type. A direct `:any` input also needs an explicit fallback.
- **Functions separate from data** — add new operations without modifying the type
- **Payloads are inspectable** — the visible case tag and fields are ordinary
  data; the tag string alone does not establish the local owner.

The class version:
- Familiar to OOP developers
- Required by some JS frameworks
- **Engine-enforced privacy** via `#_` private fields
- Supports `instanceof`

### The Recommendation

Start with `type`/`match`. For a fresh, proved local ADT, the compiler catches
missing cases. A direct `:any` parameter needs a source fallback because
callers may pass other values. The data is inspectable. The functions are
composable. Reach for classes when interop, frameworks, or engine-enforced
privacy require it.

Neither is wrong. But in a language that provides exhaustive pattern matching, the class hierarchy is rarely the tool you need first.
