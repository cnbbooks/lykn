## The Route Handlers

Each endpoint is an async function that returns a `Response`.

### JSON Response Helper

```lisp
(func json-response
  :args (:any data :number status)
  :returns :object
  :body
  (bind headers (new Headers #a(
    #a("Content-Type" "application/json")
    #a("Access-Control-Allow-Origin" "*")
    #a("Access-Control-Allow-Methods" "GET, POST, OPTIONS")
    #a("Access-Control-Allow-Headers" "Content-Type"))))
  (new Response (JSON:stringify data) (obj :status status :headers headers)))
```

The string pairs preserve the HTTP header names. The response carries the
given status and JSON body along with these headers.

### Shorten Handler

```lisp
(type ShortUrl
  :constructors
  ((Entry :string code :string url :number created-at :number clicks)))

(export (async (func handle-shorten
  :args (:any request)
  :body
  (try
    (bind body (await (request:json)))
    (if (= body:url undefined)
      (json-response (obj :error "url required") 400)
      (do
        (bind code (await (generate-unique-code)))
        (bind entry (ShortUrl:Entry code body:url (Date:now) 0))
        (await (save-entry entry))
        (json-response
          (obj :code code :short-url (template "http://localhost:8080/" code)) 200)))
    (catch e
      (json-response (obj :error e:message) 400))))))
```

### Redirect Handler

```lisp
(type ShortUrl
  :constructors
  ((Entry :string code :string url :number created-at :number clicks)))

(export (async (func handle-redirect
  :args (:string code)
  :body
  (bind entry (await (get-entry code)))
  (if (= entry null)
    (new Response "Not Found" (obj :status 404))
    (do
      (await (increment-clicks code))
      (match entry
        ((ShortUrl:Entry c url ca clicks)
         (bind headers (new Headers))
         (headers:set "Location" url)
         (new Response null (obj :status 302 :headers headers)))))))))
```

Each handler takes typed inputs, returns a Promise of Response, uses `match` on `type` variants, and returns appropriate HTTP status codes.
