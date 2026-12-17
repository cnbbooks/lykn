## The API Client

`api.lykn` wraps the `shortn` HTTP endpoints. Its two functions return records
with an `ok` flag. A successful reply carries `value`, and a failure carries
`error`. `app.lykn` recognizes those shapes with object patterns and keeps a
fallback for an unexpected reply. The fields carry the contract across the
module boundary. For a variant family used within one module, see Chapter 10's
[type declarations](../../part2/chapter10/2-type.md).

```lisp
(bind api-base "http://localhost:8080")

(export (async (func shorten-url
  :args (:string url)
  :body
  (try
    (bind response (await (fetch (template api-base "/api/shorten") (obj
      :method "POST"
      :headers (new Headers #a(#a("Content-Type" "application/json")))
      :body (JSON:stringify (obj :url url))))))
    (if (not response:ok)
      (obj :ok false :error "server error")
      (obj :ok true :value (await (response:json))))
    (catch e
      (obj :ok false :error (template "network error: " e:message)))))))

(export (async (func list-entries
  :body
  (try
    (bind response (await (fetch (template api-base "/api/list"))))
    (if (not response:ok)
      (obj :ok false :error "failed to load entries")
      (obj :ok true :value (await (response:json))))
    (catch e
      (obj :ok false :error (template "network error: " e:message)))))))
```

The `refresh-entries` consumer belongs to `app.lykn`. Its import names
`api.js`, the file emitted when `api.lykn` is compiled. It handles both known
records and an unexpected shape.

```lisp
(import "./api.js" (list-entries))

(async (func refresh-entries
  :body
  (match (await (list-entries))
    ((obj :ok true :value entries) (set-entries entries))
    ((obj :ok false :error message) (set-error message))
    (_ (set-error "unexpected response")))))
```

This pure exercise checks the same response contract without a live HTTP server.
The following text fence records its expected output for the Book docs test.

```lisp
(func describe-result
  :args (:any result)
  :returns :string
  :body
  (match result
    ((obj :ok true :value value) (template "saved " value))
    ((obj :ok false :error message) (template "failed " message))
    (_ "unexpected response")))

(console:log (describe-result (obj :ok true :value "abc")))
(console:log (describe-result (obj :ok false :error "offline")))
(console:log (describe-result (obj :ok true)))
```
```text
saved abc
failed offline
unexpected response
```

The exercise tests structural message handling only. The HTTP functions require
the Chapter 37 server to be running. The `app.lykn` consumer also uses state
helpers from §2, which are in that same module.
