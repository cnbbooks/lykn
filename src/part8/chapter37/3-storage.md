## Storage with Deno KV

Deno KV is a built-in key-value store — persistent, async, zero configuration.

```lisp
(bind kv (await (Deno:open-kv)))
(type ShortUrl
  (Entry :string code :string url :number created-at :number clicks))

(func valid-record?
  :args (:any record)
  :returns :boolean
  :body
  (and
    (= (typeof record) "object")
    (not (= record null))
    (Object:hasOwn record "code")
    (Object:hasOwn record "url")
    (Object:hasOwn record "createdAt")
    (Object:hasOwn record "clicks")
    (= (typeof record:code) "string")
    (= (typeof record:url) "string")
    (= (typeof record:created-at) "number")
    (= (typeof record:clicks) "number")))

(async (func save-entry
  :args (:any record)
  :body
  (if (valid-record? record)
    (do
      (bind entry (ShortUrl:Entry record:code record:url
                                  record:created-at record:clicks))
      (match entry
        ((ShortUrl:Entry code url created-at clicks)
         (await (kv:set #a("urls" code)
           (obj :code code :url url
                :created-at created-at :clicks clicks))))))
    (throw (new Error "save-entry: invalid record")))))

(async (func get-entry
  :args (:string code)
  :body
  (bind result (await (kv:get #a("urls" code))))
  (if (= result:value null)
    null
    (if (valid-record? result:value)
      (obj :code result:value:code :url result:value:url
           :created-at result:value:created-at :clicks result:value:clicks)
      (throw (new Error "get-entry: invalid stored record"))))))

(async (func list-entries
  :body
  (bind entries (cell #a()))
  (for-await-of entry (kv:list (obj :prefix #a("urls")))
    (if (valid-record? entry:value)
      (swap! entries (fn (:array arr)
        (conj arr (obj :code entry:value:code :url entry:value:url
                       :created-at entry:value:created-at :clicks entry:value:clicks))))
      (throw (new Error "list-entries: invalid stored record"))))
  (express entries)))

(async (func increment-clicks
  :args (:string code)
  :body
  (bind entry (await (get-entry code)))
  (if (not (= entry null))
    (do
      (bind local (ShortUrl:Entry entry:code entry:url
                                  entry:created-at entry:clicks))
      (match local
        ((ShortUrl:Entry c u ca clicks)
         (await (save-entry (obj :code c :url u
                                 :created-at ca :clicks (+ clicks 1))))))))))

(exports save-entry get-entry list-entries increment-clicks)
```

`ShortUrl` belongs to the storage module. `valid-record?` checks the exact
wire keys (`code`, `url`, `createdAt`, and `clicks`) as own properties and checks each value's primitive type before
storage constructs a local `ShortUrl:Entry`. `get-entry` and `list-entries`
return fresh plain records, while KV stores plain objects. KV serialization
and object copies do not retain nominal membership. Route inputs need the same
field validation, and any match on open data keeps an unguarded fallback.
