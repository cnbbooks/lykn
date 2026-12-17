## Working with JS Libraries

Practical patterns for common interop scenarios.

These examples import `@lykn/consl`. Set up that local package as described in Chapter 1, *Installing Lykn*. The [`@lykn/consl` README's local-package instructions](https://github.com/lykn-lang/lykn/blob/425d4c2df79e53575da2cf8b1f9bf7b359b9fb95/lib/consl/README.md#local-package-resolution) explain the repository and consumer mappings.

### A checked nested selection

`alias :object nested` selects the input object's `nested` property and checks that selected value as an object. The name `nested` there is the selector key; `child` is the leaf binding the function returns. The separate outer `nested` value makes the distinction visible. The getter records one selection for each call:

```lisp
(import "@lykn/consl" consl)

(bind nested (obj :child 999))
(bind getter-calls (array))
(bind valid-source (obj))
(Object:defineProperty valid-source "nested"
  (obj :get
    (fn ()
      (do
        (getter-calls:push "valid")
        (obj :child 7)))))

(func selected-child
  :args ((object (alias :object nested
                        (object (default :number child 7)))))
  :returns :number
  :body child)

(consl:log "valid" (selected-child valid-source)
           "getter calls" getter-calls)

(bind invalid-source (obj))
(Object:defineProperty invalid-source "nested"
  (obj :get
    (fn ()
      (do
        (getter-calls:push "invalid")
        "not an object"))))

(try
  (consl:log "invalid" (selected-child invalid-source))
  (catch error
    (consl:log "caught" error:name error:message)))

(consl:log "outer nested" nested "getter calls" getter-calls)
```

The checked call returns `7` and records one `valid` getter call. The string selected by the second getter produces `TypeError selectedChild: arg 'nested' expected object, got string`, which the `try` catches. The outer value is still `{ child: 999 }`. With `lykn compile --strip-assertions`, that runtime object check is removed: the string is accepted and the defaulted `child` value is `7`.

### Callback-Based APIs

Most JavaScript APIs accept callbacks. `fn` (arrow functions, no `this` binding) handles these naturally:

```lisp
;; Express-style handler. `make-express-app` stands in for an imported
;; JavaScript library factory.
(bind app (make-express-app))
(app:get "/users" (fn (:any req :any res)
  (bind users (get-users))
  (res:json users)))
```

The callback is an `fn` — it receives `req` and `res` as explicit arguments. No `this` needed.

### DOM Manipulation

```lisp
(bind el (document:get-element-by-id "counter"))
(bind count (cell 0))

(func update-display
  :body (set! el:text-content (template (express count))))

(el:add-event-listener "click" (fn (:any event)
  (swap! count (fn (:number n) (+ n 1)))
  (update-display)))
```

The DOM element is accessed via colon syntax. State is managed in a cell. The click handler updates the cell and refreshes the display. No `this`, no class, no method binding.

### API Responses with Structural `match`

```lisp
(bind response (await (fetch "/api/users")))
(bind data (await (response:json)))

(match data
  ((obj :ok true :users users) (render users))
  ((obj :ok false :error msg) (show-error msg))
  (_ (show-error "unexpected response")))
```

JavaScript APIs return plain objects. Structural `match` (Ch 10) handles them without wrapping in ADTs. The `obj` pattern checks property existence and destructures in one step.

### Validate and reconstruct a local ADT

Decoded JSON and enumerable copies carry fields, not a local owner's
identity. Check the fields your application accepts, then use its constructors
to rebuild a value. This complete program shows the plain decoded value
falling through, followed by the reconstructed nested value matching.

```lisp
(type Label Missing (Text :string value))
(type Envelope (Wrapped :Label label))

(func describe-envelope
  :args (:any envelope)
  :returns :string
  :body
  (match envelope
    ((Envelope:Wrapped (Label:Text value)) (template "text: " value))
    (_ "outside Envelope")))

(func validate-envelope
  :args (:any input)
  :returns :any
  :body
  (if (and
        (and (!= input null) (= (typeof input) "object"))
        (= input:tag "Wrapped")
        (Object:hasOwn input "label")
        (and
          (and (!= input:label null) (= (typeof input:label) "object"))
          (= input:label:tag "Text")
          (Object:hasOwn input:label "value")
          (= (typeof input:label:value) "string")))
    (Envelope:Wrapped (Label:Text input:label:value))
    null))

(bind original (Envelope:Wrapped (Label:Text "hello")))
(bind enumerable-copy (Object:assign (obj) original))
(bind decoded (JSON:parse (JSON:stringify original)))
(bind malformed
  (obj :tag "Wrapped" :label (obj :tag "Text" :value 42)))
(console:log (describe-envelope original))
(console:log (describe-envelope enumerable-copy))
(console:log (describe-envelope decoded))
(console:log (describe-envelope (validate-envelope decoded)))
(console:log (describe-envelope (validate-envelope malformed)))
```
```text
text: hello
outside Envelope
outside Envelope
text: hello
outside Envelope
```

The enumerable copy and JSON round-trip retain visible fields but lose private
owner identity. Validation rejects the wrong payload type and rebuilds only
accepted data. The `tag` fields help validate the external format, but matching
them alone never creates nominal identity. The constructor calls do. For the
shorter structural contrast, see [Chapter 10 §10.5](../../part2/chapter10/5-structural.md); for the local value contract, see [§10.2](../../part2/chapter10/2-type.md).

### Class-Based Libraries

When a library requires `new` or expects `this`-bound methods:

```lisp
(import "@lykn/consl" consl)

(bind ws (new WebSocket "ws://localhost:8080"))

(ws:add-event-listener "message" (fn (:any event)
  (bind data (JSON:parse event:data))
  (match data
    ((obj :type "chat" :text t) (display-message t))
    (_ (consl:log "unknown message type")))))
```

`new` creates the instance. Event listeners use `fn` (no `this` needed — the data arrives as arguments or properties of the event object).
