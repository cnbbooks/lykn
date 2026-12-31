## A generated provider's four tests

In an existing directory, create a new child and run its own project commands.
The destination must be absent.

```sh
lykn plugin create test-plugin --path .
cd test-plugin
lykn build
lykn test
lykn dist
```

The generated `test/mod_test.lykn` imports the built package through its
placeholder identity. Here is the complete starter for this name.

```lisp
(import-macros "testing" (test is-equal))
(import "@your-scope/test-plugin" (greet))

(test "test-plugin: greeting"
  (is-equal (greet "Hello," "Ada") "Hello, Ada!"))

(test "test-plugin: default-name greeting"
  (is-equal (greet "Hello," "World") "Hello, World!"))

(test "test-plugin: Unicode greeting"
  (is-equal (greet "Hello," "雪") "Hello, 雪!"))

(test "test-plugin: empty-name greeting"
  (is-equal (greet "Hello," "") "Hello, !"))
```

The actual project run should report four passed and zero failed. The
documentation fence checks compilation. Run the generated project to exercise
the assertions. The `testing` and `testing/` imports deliberately retain
`jsr:@lykn/testing@0.5.2` and its subpath prefix. Host and package versions
have independent release histories.

The testing macros expand to Deno tests and an assert import. If loading
dependencies fails before any test name runs, check dependency access and
resolution. The child's `deno.lock` records resolved runtime dependencies
such as assert and internal and may list testing as a workspace declaration.
Review and commit the real lock. The compiler uses its own configuration and
frozen lock. After a successful run, `lykn test -- --cached-only --frozen`
replays the runtime with its cache and lock. Macro acquisition and compilation
can still need their own dependencies.

The tooling is in place. Next, follow the source through the kernel and surface compilers to see how those commands turn Lykn into JavaScript.

