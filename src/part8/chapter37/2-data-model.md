## The Data Model

One `type` declaration defines the data flowing through the server:

```lisp
(type ShortUrl
  :constructors
  ((Entry
    :string code
    :string url
    :number created-at
    :number clicks)))
```

Every short URL entry has a code, the original URL, a creation timestamp, and a click counter. The compiler tracks this shape throughout the codebase.

The later fences repeat `ShortUrl` where they need an isolated declaration.
In separate modules, import the original owner. Redeclaring the same cases
creates a different owner.
