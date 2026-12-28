## Running Lykn Code

There are three ways to run Lykn, each suited to a different context. Think of them as the three weapons the Inquisition actually remembered to bring.

### `lykn run`

The primary workflow — compile and run in one step:

```sh
lykn run hello.lykn
```

That's it. The compiler produces JavaScript and executes it via Deno. For inspecting the compiled output before running, use `lykn compile`:

```sh
lykn compile hello.lykn          # print JS to stdout
lykn compile hello.lykn -o hello.js  # write to file
```

The `--strip-assertions` flag removes all type checks and contracts, producing minimal JavaScript for production:

```sh
lykn compile hello.lykn --strip-assertions -o hello.min.js
```

### The Browser

Lykn ships a browser bundle that lets you write s-expressions directly in HTML:

```html
<script src="dist/lykn-browser.js"></script>
<script type="text/lykn">
  (bind el (document:get-element-by-id "output"))
  (set! el:text-content "Hello from Lykn!")
</script>
```

The browser shim finds every `<script type="text/lykn">` tag, compiles it, and evaluates the result. It also provides a programmatic API:

```javascript
lykn.compile('(+ 1 2)')   // → "1 + 2;\n"
lykn.run('(+ 1 2)')       // → 3
await lykn.load('/app.lykn')
```

The full browser story — loading external `.lykn` files, working with the DOM, inline macros — is covered in later chapters. For now, know that it exists and that it works.

### The Formatter and Checker

The same `lykn` binary also formats and checks:

```sh
lykn fmt hello.lykn          # format to stdout
lykn fmt -w hello.lykn       # format in place
lykn check hello.lykn        # syntax check
```

The formatter produces consistently indented Lykn source. The checker
also checks types and other language rules without writing compiled output.

#### Ask Lykn to fill in a return type

Save this function in `limits.lykn`.

```lisp,run
(func retry-limit
  :args (:number n)
  :body (if (< n 0) 0 n))

(console:log (retry-limit -1) (retry-limit 3))
```

It prints `0 3`. The function returns either zero or the number it was
given. Both paths establish the same return type. Try previewing the
annotation before saving it.

```sh
lykn fmt --add-missing-returns limits.lykn
lykn fmt --add-missing-returns --write limits.lykn
```

You'll see `:returns :number` just before `:body`. Only the second command
edits the file. You can also use `lykn compile --add-missing-returns limits.lykn`
to get suggestions alongside ordinary compilation.

Lykn leaves the parameters and any return type you wrote alone. It
can fill in proven scalar, local constructor and simple closure results.
It leaves uncertain cases for you.
For instance, `(Number "absent")` produces `NaN`. Adding a `:number`
return check there would turn an ordinary return into an exception.

Both `Some` payloads establish the type argument below.
`None` alone cannot choose a type argument. Write `:args ()`
for a zero-argument factory if you want a portable exact return suggestion.
The preview offers `(:Option :number)` for `lookup-limit` and
`(:-> (:number) :number)` for `factory`.

```lisp,run
(type (Option T) :constructors ((Some :T value) None))
(func lookup-limit :args (:boolean fast)
  :body (if fast (Option:Some 0) (Option:Some 42)))
(func factory :args () :body (fn (:number n) (+ n 1)))
(console:log (JSON:stringify (lookup-limit true))
  (JSON:stringify (lookup-limit false)) ((factory) 41))
```
