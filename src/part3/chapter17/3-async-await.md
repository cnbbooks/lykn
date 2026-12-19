## Async/Await in Lykn

Async/await is syntactic sugar over promises. `async` makes a function return a promise. `await` pauses execution until a promise settles.

### `async` as a Wrapper

In Lykn, `async` wraps a function form such as `func`, `fn` or `lambda`:

```lisp
(async (func fetch-user
  :args (:string id)
  :body
  (bind response (await (fetch (template "/api/users/" id))))
  (await (response:json))))
```

```javascript
async function fetchUser(id) {
  if (typeof id !== "string")
    throw new TypeError(
      "fetch-user: arg 'id' expected string, got " + typeof id);

  const response = await fetch(`/api/users/${id}`);
  return await response.json();
}
```

`async` sets `async: true` on the compiled function. Type checks, contracts, everything else works the same — it's just an async function now.

### Async `fn`

```lisp
(bind handler (async (fn (:any event)
  (bind data (await (fetch-data)))
  (process data))))
```

```javascript
const handler = async (event) => {
  const data = await fetchData();
  process(data);
};
```

### `await` Is Unary

`(await expr)` compiles to `await expr`. It can only appear inside an `async` function — or at the top level of a module.

The compiler checks the immediately enclosing execution context. A nested
ordinary function remains synchronous even inside an async function. A
nested `async` callback has its own permission to await. Parameter defaults
and class field initializers cannot directly await, even when the surrounding
function or method is async. A callback defined in a default may itself be
async. Constructors and accessors remain synchronous.

For example, this callback has its own async body:

```lisp
(func make-reader :args () :body
  (async (fn () (await (Promise:resolve 41)))))
(bind read-value (make-reader))
(console:log (await (read-value)))
```

It prints `41`. Removing `async` from the callback makes the inner `await`
invalid. The compiler reports `await is not allowed in synchronous callable`.
An `await` directly in a parameter default instead reports that it is not
allowed in a formal initializer.

Macros can produce an `await` form. Its context is the place where the
expanded form executes. A macro does not make its caller async automatically.
See Chapter 33 for expansion and module visibility.

### Top-Level Await

At the top level of an ESM module, `await` works without wrapping in `async`:

```lisp
(import "@lykn/consl" consl)

(bind config (await (load-config "app.json")))
(bind db (await (connect config:database-url)))
(consl:log "Ready")
```

```javascript
import consl from "@lykn/consl";

const config = await loadConfig("app.json");
const db = await connect(config.databaseUrl);
consl.log("Ready");
```

No async wrapper needed. The module itself is the async context. This is one of the quiet benefits of ESM-only — top-level await is free.
