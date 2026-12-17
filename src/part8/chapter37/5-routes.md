## The Route Handlers

Each endpoint is an async function that returns a `Response`.

### JSON Response Helper

```lisp
(bind cors-headers (obj
  :access-control-allow-origin "*"
  :access-control-allow-methods "GET, POST, OPTIONS"
  :access-control-allow-headers "Content-Type"))

(func json-response
  :args (:any data :number status)
  :returns :any
  :body
  (bind headers (new Headers))
  (headers:set "Content-Type" "application/json")
  (headers:set "Access-Control-Allow-Origin" "*")
  (new Response (JSON:stringify data) (obj :status status :headers headers)))
```

### Shorten Handler

```lisp
(export (async (func handle-shorten
  :args (:any request)
  :body
  (try
    (bind body (await (request:json)))
    (if (or
          (not (= (typeof body) "object"))
          (= body null)
          (not (Object:hasOwn body "url"))
          (not (= (typeof body:url) "string"))
          (= body:url ""))
      (json-response (obj :error "url required") 400)
      (do
        (bind code (await (generate-unique-code)))
        (bind entry (obj :code code :url body:url
                         :created-at (Date:now) :clicks 0))
        (await (save-entry entry))
        (json-response
          (obj :code code :short_url (template "http://localhost:8080/" code)) 200)))
    (catch e
      (json-response (obj :error e:message) 400))))))
```

### Redirect Handler

```lisp
(export (async (func handle-redirect
  :args (:string code)
  :body
  (bind entry (await (get-entry code)))
  (if (= entry null)
    (new Response "Not Found" (obj :status 404))
    (do
      (await (increment-clicks code))
      (do
        (bind headers (new Headers))
        (headers:set "Location" entry:url)
        (new Response null (obj :status 302 :headers headers))))))))
```

Handlers accept open HTTP and JSON values, so validate own fields and
primitive types before using them. Route and storage APIs pass plain records;
`ShortUrl` remains private inside storage. This also keeps malformed request
data on the explicit 400 path instead of treating a matching key as proof of
membership.
