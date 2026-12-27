## `type`: Defining Algebraic Data Types

The `type` form defines a new data type with one or more variants, each with its own named fields.

Every declaration requires a `:constructors` list. A bare name in that
list denotes a singleton case. A fielded case has a list of its own, even
when it is the only alternative.

```lisp,run
(type Counter :constructors ((Count :number count)))
(bind counter (Counter:Count 3))
(console:log
  (match counter
    ((Counter:Count n) n)))
```

The outer list contains the alternatives. The inner list names `Count`
and its field, with the type before the field name. `(Counter:Count 3)`
constructs a value. The pattern `(Counter:Count n)` selects the case and
binds its field. To export an existing owner from a module, use
`(exports (type Counter))`.

### Basic Types

```lisp
(type Option
  :constructors
  ((Some :any value)
   None))

(type Result
  :constructors
  ((Ok :any value)
   (Err :any error)))
```

Here is a simplified view of the JavaScript values and functions in each
owner namespace. The compiler also attaches owner identity information
and emits the field checks.

```javascript
const Option = {
  Some(value) {
    return Object.freeze({tag: "Some", value: value});
  },
  None: Object.freeze({tag: "None"}),
};
```

```javascript
const Result = {
  Ok(value) {
    return Object.freeze({tag: "Ok", value: value});
  },
  Err(error) {
    return Object.freeze({tag: "Err", error: error});
  },
};
```

### Multi-Field Constructors

```lisp
(type Shape
  :constructors
  ((Circle :number radius)
   (Rect :number width :number height)
   Point))
```

```javascript
const Shape = {
  Circle(radius) {
    if (typeof radius !== "number" || Number.isNaN(radius))
      throw new TypeError(
        "Circle: field 'radius' expected number, got " + typeof radius);

    return Object.freeze({tag: "Circle", radius: radius});
  },
  Rect(width, height) {
    if (typeof width !== "number" || Number.isNaN(width))
      throw new TypeError(
        "Rect: field 'width' expected number, got " + typeof width);

    if (typeof height !== "number" || Number.isNaN(height))
      throw new TypeError(
        "Rect: field 'height' expected number, got " + typeof height);

    return Object.freeze({tag: "Rect", width: width, height: height});
  },
  Point: Object.freeze({tag: "Point"}),
};
```

### What You're Looking At

Several things are worth noticing in that output:

**Named fields.** `{ tag: "Circle", radius: 5 }` is debuggable — `console.log` shows the field names. Not `{ tag: "Circle", _0: 5 }`.

**A zero-field case is a singleton value.** `Shape:Point` names the frozen value `{ tag: "Point" }` directly. A fielded case such as `Shape:Circle` names a constructor function, so `(Shape:Circle 5)` creates a value. `(Shape:Point)` is a call and is rejected because `Point` has no fields. Qualified patterns check the owner as well as the case.

**All fields require type annotations.** `:any` is the explicit opt-out. Same convention as `func` parameters and `fn` params — if you declare a type, it's enforced.

**Construction and updates.** Checked compilation makes `(Shape:Circle "not a number")`
throw a `TypeError`. Compiling with `--strip-assertions` removes that
runtime type check. Both builds freeze the case before returning it.
You can replace a circle by constructing another one. Anyone holding
the first circle still sees its original radius.

Freezing is shallow. If a field contains a measurement object, the
field always points to that object. Someone with another reference
can still change the measurement. [Try this with a reading](../../part3/chapter14/4-interop-spectrum.html#try-a-frozen-outer-reading).

**Constructors are values.** With the concrete `Option` above, you can
pass `Option:Some` to `map`. The expression `(items:map Option:Some)` wraps
every element in `Some`.

### When two fields must agree

Suppose a parcel has a recorded weight and a new measurement. Writing
`:any` twice leaves the two fields independent. How would you say that
the choice of type should apply to both?

```lisp,run
(type (Change T) :constructors ((Revised :T before :T after)))
```

The head introduces one type parameter. Both fields refer to the same
slot. Try `lykn check` on this declaration by itself.
[Section 10.8](8-option-result.html) shows how a constructor can infer
the slot from its fields and how a typed binding can supply missing
arguments.

### When the result chooses the type

An empty scale has no weight to report. Can we describe the missing
reading before we have a number? Here's a function with no inputs.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))

(func (empty-option A)
  :args ()
  :returns (:Option :A)
  :body Option:None)

(bind (:Option :number) weight (empty-option))
(bind (:Option :string) label (empty-option))
(console:log (= weight label))
```

This prints `true`. The two bindings describe different kinds of
answers. Both hold the very same empty case. The compiler gets the
missing type from each binding, so the function needs no extra argument.

Try replacing the weight binding with `(bind weight (empty-option))`.
There is no input and no expected result type, so the compiler cannot
choose A. Put `(:Option :number)` back on the binding. A later use
of `weight` can't make that choice for an earlier call.

Compare this with [the two calls to identity](../chapter7/1-func.html).
In both examples the caller gets to choose the type. Here the result
is the only place that can tell us what the caller chose.

### What does the function return?

A station sends a temperature of 17 degrees. Should a function that
packages the reading declare `:returns :number`? Predict what the
caller gets back before looking at the last line.

```lisp,run
(type Reading :constructors ((Sample :number degrees) Missing))

(func measure
  :args (:number degrees)
  :returns :Reading
  :body (Reading:Sample degrees))

(bind reading (measure 17))
(console:log reading:degrees)
```

The program prints `17`. Notice the work the caller did to get that
number. It took the `degrees` field out of the returned case. If we'd
received a bare number, there would have been no field to read.

Now change just the return annotation. Here is the complete experiment
so you can check it in a separate file.

```lisp,skip
(type Reading :constructors ((Sample :number degrees) Missing))

(func measure
  :args (:number degrees)
  :returns (:Reading :number)
  :body (Reading:Sample degrees))

(bind reading (measure 17))
(console:log reading:degrees)
```

`lykn check` rejects `(:Reading :number)` at `:returns`.
`Reading` has no type parameters to fill. The declaration of
`Sample` already tells us that its field holds a number. Write
`:Reading` to name the family. Even `Reading:Missing`, which has
no number inside it, belongs to that same family.

This distinction matters when debugging. A malformed annotation stops
compilation, even with `--strip-assertions`. A well-formed annotation
and a bad value can instead give you a runtime error in a checked build.
Let's see what happens when a constructor receives the wrong value.

### A complete field check

This module imports `@lykn/consl`; use the local-package setup in Chapter 1, *Installing Lykn*, and the [`@lykn/consl` README's local-package instructions](https://github.com/lykn-lang/lykn/blob/425d4c2df79e53575da2cf8b1f9bf7b359b9fb95/lib/consl/README.md#local-package-resolution).

`Count` is a fielded constructor function: its `value` field is checked when the constructor runs in checked output. `Unspecified` has no fields, so it is a singleton value rather than a function call. This complete module catches the field error:

```lisp
(import "@lykn/consl" consl)

(type Measurement
  :constructors
  ((Count :number value)
   Unspecified))

(consl:log "valid" (Count 12))
(consl:log "zero-field value" Unspecified)

(try
  (consl:log "invalid" (Count "twelve"))
  (catch error
    (consl:log "caught" error:name error:message)))
```

The checked output logs `valid { tag: "Count", value: 12 }`, the `Unspecified` object, and `caught TypeError Count: field 'value' expected number, got string`. Compile the same source with `lykn compile --strip-assertions` and the last call instead logs a `Count` object whose `value` is the string `"twelve"`; the runtime field check has been removed.
