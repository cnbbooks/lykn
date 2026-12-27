## Storage with Deno KV

Deno KV is a built-in key-value store — persistent, async, zero configuration.

```lisp
(type ShortUrl
  :constructors
  ((Entry :string code :string url :number created-at :number clicks)))

(bind kv (await (Deno:open-kv)))

(export (async (func save-entry
  :args (:any entry)
  :body
  (match entry
    ((ShortUrl:Entry code url created-at clicks)
     (await (kv:set #a("urls" code)
       (obj :code code :url url
            :created-at created-at :clicks clicks))))
    (_ (do (throw (new Error "save-entry: value is outside Entry"))))))))

(export (async (func get-entry
  :args (:string code)
  :body
  (bind result (await (kv:get #a("urls" code))))
  (if (= result:value null)
    null
    (ShortUrl:Entry result:value:code result:value:url
           result:value:created-at result:value:clicks)))))

(export (async (func list-entries
  :body
  (bind entries (cell #a()))
  (for-await-of entry (kv:list (obj :prefix #a("urls")))
    (swap! entries (fn (:array arr)
      (conj arr (ShortUrl:Entry entry:value:code entry:value:url
                       entry:value:created-at entry:value:clicks)))))
  (express entries))))

(export (async (func increment-clicks
  :args (:string code)
  :body
  (bind entry (await (get-entry code)))
  (if (not (= entry null))
    (match entry
      ((ShortUrl:Entry c u ca clicks)
       (await (save-entry (ShortUrl:Entry c u ca (+ clicks 1))))))))))
```

The storage module converts between `ShortUrl:Entry` values and plain JSON-serializable objects for KV. Internal data uses the declared owner and case, while stored data uses plain objects.
