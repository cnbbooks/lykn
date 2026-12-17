## The Data Model

Storage has one private nominal type. It is an implementation detail of
`storage.lykn`, not the wire format used by routes, JSON, or Deno KV.

```lisp
(type ShortUrl
  (Entry
    :string code
    :string url
    :number created-at
    :number clicks))
```

Every stored entry has a code, the original URL, a creation timestamp, and a
click counter. The module validates these fields at its boundary, reconstructs
a local `ShortUrl:Entry` for internal matching, and writes a plain object to
KV. The actual KV keys are `code`, `url`, `createdAt`, and `clicks`; Lykn's
`:created-at` source field lowers to the `createdAt` JavaScript key. The
`ShortUrl` owner never crosses the storage module boundary.

The declaration is repeated in §3 as a doctest preamble; include it only once
in the actual `storage.lykn` source.
