## Wiring It Up

The entry point ties form submission, state, rendering, and the API together.
This code belongs to `app.lykn` and imports the request wrapper from the
compiled `api.js`. Its object patterns use the same response fields as §3.
The fallback handles an unrecognized reply shape.

```lisp
(import "./api.js" (shorten-url))

(bind form (document:get-element-by-id "shorten-form"))
(bind input (document:get-element-by-id "url-input"))

(form:add-event-listener "submit" (async (fn (:any event)
  (event:prevent-default)
  (bind url input:value)
  (set-error null)
  (match (await (shorten-url url))
    ((obj :ok true :value _)
     (set! input:value "")
     (await (refresh-entries)))
    ((obj :ok false :error message)
     (set-error message))
    (_ (set-error "unexpected response"))))))

;; Initial load
(await (refresh-entries))
```

The flow:

1. Page loads, compiled JS runs
2. `refresh-entries` fetches existing URLs from the server
3. State updates, `render` runs, entries appear
4. User submits form → `shorten-url` POSTs to server
5. On success: clear input, refresh entries
6. On error: update state with error message, re-render

Every state change goes through `update-state`, which calls `render`.
The handler depends on the browser DOM, the state/render functions from the
other app sections, the compiled API module, and a running Chapter 37 server.
This Book excerpt is compile-checked; the pure response-shape exercise in §3
is executable without those integrations.
