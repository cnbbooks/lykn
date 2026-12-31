## Building for Deployment

This small example demonstrates a static deployment layout. The preceding UI
sections describe the larger application. Create a fresh directory named
`shortn-deploy-layout` with separate `producer` and `consumer` directories.
Save each input below at its named path. The consumer's configuration,
verifier and preview remain outside the copied site.

```sh
mkdir shortn-deploy-layout
cd shortn-deploy-layout
mkdir -p producer/packages/shortn-ui consumer
```

Save this as `producer/project.json`.

<!-- s03:producer-config -->
```json
{}
```

Save this as `producer/index.html`. The API base is read from the page and
the module is loaded relative to the HTML.

<!-- s03:html -->
```html
<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>Deployment layout check</title></head>
<body data-api-base="https://api.shortn.example.com">
<p id="status"></p>
<script type="module" src="dist/app.js"></script>
</body>
</html>
```

Save this as `producer/packages/shortn-ui/api.lykn`.

<!-- s03:api -->
```lisp
(func endpoint
  :args (:string base :string path)
  :returns :string
  :body (template base path))
(exports endpoint)
```

Save this as `producer/packages/shortn-ui/render.lykn`.

<!-- s03:render -->
```lisp
(func status-message
  :args (:string url)
  :returns :string
  :body (template "API endpoint: " url))
(exports status-message)
```

Save this as `producer/packages/shortn-ui/app.lykn`. Its imports name the
runtime JavaScript files beside `app.js`. The body attribute above supplies
the value exposed as `dataset.apiBase`.

<!-- s03:app -->
```lisp
(import "./api.js" (endpoint))
(import "./render.js" (status-message))
(bind api-base document:body:dataset:api-base)
(bind output (document:get-element-by-id "status"))
(set! output:text-content (status-message (endpoint api-base "/api/list")))
```

From the example root, enter the producer and create the output parent. Compile
each file explicitly, then copy the HTML. `lykn compile` accepts one file and
preserves the written module specifiers. It does not compile dependencies or
copy static assets. The strip option removes type checks and contracts.

```sh
cd producer
mkdir -p target/site/dist
lykn compile packages/shortn-ui/api.lykn --strip-assertions -o target/site/dist/api.js
lykn compile packages/shortn-ui/render.lykn --strip-assertions -o target/site/dist/render.js
lykn compile packages/shortn-ui/app.lykn --strip-assertions -o target/site/dist/app.js
cp index.html target/site/index.html
mkdir -p ../consumer/target/site
cp -R target/site/. ../consumer/target/site/
cd ../consumer
```

The site contains the HTML and the three served modules. Keep any accompanying
`.d.ts` files in the copied layout as well. Copying the whole tree preserves the
relative imports without a consumer import map. Deploy that tree to a static
host. For ordinary workspace builds use `lykn build`, and for package payload
staging use `lykn dist`. The `build --browser` branch builds Lykn's own compiler
bundle and does not build this application. See
[Chapter 31](../../part7/tooling31/2-commands.html) for the file compiler and
[Portable workspace staging](../../part7/tooling35/2-portable-workspace.html) for
workspace configuration.

### Local deployment controls

Save `consumer/project.json` as shown below. This consumer checks the imported
helpers from the copied site without loading the browser DOM.

<!-- s03:consumer-config -->
```json
{}
```

Save this as `consumer/verify.lykn`.

<!-- s03:consumer-verify -->
```lisp
(import "./site/dist/api.js" (endpoint))
(import "./site/dist/render.js" (status-message))
(bind value (status-message (endpoint "https://api.shortn.example.com" "/api/list")))
(if (not (= value "API endpoint: https://api.shortn.example.com/api/list"))
  (throw (new Error "Relocated module output mismatch")))
(console:log "PASS relocated deployment modules" value)
```

From the consumer, compile and run the verifier.

```sh
lykn compile verify.lykn -o target/verify.js
lykn run --no-prompt --cached-only target/verify.js
```

The verifier should print the endpoint message. To observe the difference
between checked and stripped output, save these two probe programs in the
producer. Their deliberately wrong argument is test data.

<!-- s03:debug-verify -->
```lisp
(import "./debug/api.js" (endpoint))
(console:log (endpoint (JSON:parse "4") "/api/list"))
```

Save the preceding block as `producer/verify-debug.lykn` and the following
block as `producer/verify-strip.lykn`.

<!-- s03:strip-verify -->
```lisp
(import "./site/dist/api.js" (endpoint))
(bind value (endpoint (JSON:parse "4") "/api/list"))
(if (not (= value "4/api/list")) (throw (new Error "Strip control mismatch")))
(console:log "PASS stripped assertion control" value)
```

From the consumer, return to the producer. The first run below should fail
with a type error; the second should print the stripped control value.

```sh
cd ../producer
mkdir -p target/debug
lykn compile packages/shortn-ui/api.lykn -o target/debug/api.js
lykn compile verify-debug.lykn -o target/verify-debug.js
lykn compile verify-strip.lykn -o target/verify-strip.js
lykn run --no-prompt --cached-only target/verify-debug.js
lykn run --no-prompt --cached-only target/verify-strip.js
cd ../consumer
```

For a local preview, save the following as `consumer/serve.lykn`. It serves
only the four named resources from the copied site. Other paths return 404.

<!-- s03:serve -->
```lisp
(func file-response
  :args (:string path :string content-type)
  :returns :any
  :body
  (new Response (Deno:read-text-file-sync path)
    (obj :headers (new Headers #a(#a("Content-Type" content-type))))))

(func static-response
  :args (:any request)
  :returns :any
  :body
  (bind parsed-url (new URL request:url))
  (match parsed-url:pathname
    ("/" (file-response "./target/site/index.html" "text/html; charset=utf-8"))
    ("/dist/app.js" (file-response "./target/site/dist/app.js" "text/javascript; charset=utf-8"))
    ("/dist/api.js" (file-response "./target/site/dist/api.js" "text/javascript; charset=utf-8"))
    ("/dist/render.js" (file-response "./target/site/dist/render.js" "text/javascript; charset=utf-8"))
    (_ (new Response "Not Found" (obj :status 404)))))

(Deno:serve (obj :hostname "127.0.0.1" :port 18404) static-response)
```

Run from the consumer with access restricted to the site and loopback port.

```sh
lykn run --allow-read=target/site --allow-net=127.0.0.1:18404 serve.lykn
```

The preview exposes the HTML and module URLs under
`http://127.0.0.1:18404/`. The local helper and resource checks establish the
layout. Browser DOM behavior, the remote API and hosted deployment require
their own checks.
