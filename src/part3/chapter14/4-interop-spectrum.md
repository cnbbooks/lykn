## The Interop Spectrum

Not all code needs the same level of surface safety. A real Lykn project has a spectrum.

### Pure Surface

Data modeling, business logic, and algorithms. `type`, `match`, `func`, and
`bind` provide checks for values whose local origin the compiler can prove;
bindings are immutable. An object can still change through another alias, so
construction-time field checks are not a promise that its payload stays valid
forever. See [Chapter 10's bounded match check](../../part2/chapter10/7-exhaustiveness.html)
for the routes that preserve or lose a closed-family proof.

### Light Interop

Calling JS APIs with `fn` callbacks. Using colon syntax for method calls. Structural `match` on API responses. Still surface Lykn — just touching JS values that arrived from outside.

### Heavy Interop

Wrapping class-based libraries. DOM manipulation with direct property assignment. Framework integration requiring `this`. Kernel passthrough for classes, `js:bind` for method extraction, compound assignment operators for mutations.

### A reference can change through an alias

JavaScript passes object references to functions. `bind` prevents rebinding a
name, but it does not make the object deeply immutable. This function receives
the same `Reading` object as its caller and changes one payload field:

```lisp,run
(import "@lykn/consl" consl)

(type Reading
  (Value :number amount)
  Missing)

(func overwrite :args (:any data) :body
  (set! data:amount "changed"))
(func display :args (:number amount) :returns :string :body
  (template "value " amount))

(bind reading (Reading:Value 23))
(overwrite reading)

(try
  (consl:log
    (match reading
      ((Reading:Value amount) (display amount))
      (Reading:Missing "empty")
      (_ "not a Reading")))
  (catch problem (consl:log problem:message)))

(consl:log
  (match reading
    ((Reading:Value amount)
      (if (= (typeof amount) "number")
        (display amount)
        "invalid amount"))
    (Reading:Missing "empty")
    (_ "not a Reading")))
```

```text
display: arg 'amount' expected number, got string
invalid amount
```

Save this as `reading.lykn` in a project where `@lykn/consl` resolves. Compile
and run it in checked mode, then compile the same source with assertions
stripped:

```sh
lykn compile reading.lykn -o target/reading-checked.js
lykn run target/reading-checked.js
lykn compile reading.lykn --strip-assertions -o target/reading-stripped.js
lykn run target/reading-stripped.js
```

That is the checked output. The stripped run prints:

```text
value changed
invalid amount
```

The checked function call validates the payload when it reaches `display`.
Stripping removes that generated argument check, so the first match can pass
the string through. The later `typeof` branch is source code and remains in
both builds. It validates the payload before calling `display`; it does not
prove that an arbitrary object belongs to `Reading` or keep the object from
changing again. Include a fallback when a value may have come from an open
route.

### The Principle

Push as much code as possible toward the pure surface end. Use interop for the boundary — the thin layer where Lykn meets the JS world. Keep the interior functional.

The boundary is visible in `js:` calls and kernel forms, but object references
can also pass through ordinary function calls and mutable cells. A code
reviewer should follow those references as well. For ADT matches, the compiler
keeps only the local owner evidence it can still establish; the payload needs
its own check after an outside write.

This is the same principle as Elm's ports, Haskell's IO monad, or Rust's `unsafe` blocks: a safe interior with controlled, marked exits. Lykn's version is lighter — no monad, no type-level enforcement — but the architectural guidance is the same. Safety by default. Escape by choice.
