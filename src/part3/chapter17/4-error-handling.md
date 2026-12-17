## Error Handling in Async

Async errors are promises that reject. Two mechanisms for handling them.

### try/catch with await

```lisp
(import "@lykn/consl" consl)

(async (func safe-fetch
  :args (:string url)
  :body
  (try
    (bind response (await (fetch url)))
    (if (not response:ok)
      (throw (new Error (template "HTTP " response:status))))
    (await (response:json))
    (catch e
      (consl:error (template "Fetch failed: " e:message))
      null))))
```

```javascript
import consl from "@lykn/consl";

async function safeFetch(url) {
  if (typeof url !== "string")
    throw new TypeError(
      "safe-fetch: arg 'url' expected string, got " + typeof url);

  try {
    const response = await fetch(url);
    if (!response.ok)
      throw new Error(`HTTP ${response.status}`);
    return await response.json();
  } catch (e) {
    consl.error(`Fetch failed: ${e.message}`);
    return null;
  }
}
```

### The Result Pattern

For expected failures, return `Result` instead of catching:

```lisp
(type Result (Ok :any value) (Err :string message))

(async (func safe-fetch
  :args (:string url)
  :body
  (try
    (bind response (await (fetch url)))
    (Result:Ok (await (response:json)))
    (catch e
      (Result:Err e:message)))))

;; Caller uses match
(match (await (safe-fetch "/api/data"))
  ((Result:Ok data) (process data))
  ((Result:Err msg) (show-error msg))
  (_ (show-unrecognized-response)))
```

This is a local `Result` family: `safe-fetch` constructs `Result:Ok` and
`Result:Err`, and the caller names those same cases. The fallback remains
because the awaited function call is an open subject.

The distinction, reinforced from Chapters 9 and 10:

- **try/catch** for unexpected failures — network errors, bugs, resource exhaustion
- **`Result`** for expected failures — 404, invalid input, authentication denied

If you can enumerate the failure modes, return `Result`. If you can't, let the exception propagate.

### Common Pitfalls

**Forgetting to `await`**: `(bind data (fetch url))` binds a Promise, not the data. You need `(bind data (await (fetch url)))`.

**Swallowing errors**: a `.catch` that logs but doesn't rethrow silently hides failures. If the caller needs to know about the error, rethrow it or return `Result`.

**`await` is shallow**: `(await promise)` waits for *that* promise, not for promises nested inside the resolved value. If the resolved value is an array of promises, you still need `Promise:all`.
