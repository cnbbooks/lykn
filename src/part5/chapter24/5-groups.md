## Capture Groups

### Numbered Groups

`(...)` captures and assigns a number:

```lisp
(import "@lykn/consl" consl)

(bind rx (regex "(\\w+)@(\\w+\\.\\w+)"))
(bind m (rx:exec "alice@example.com"))
(consl:log-lines #a((get m 1) (get m 2)))
;; → "alice", "example.com"
```

### Named Groups

`(?<name>...)` for self-documenting captures:

```lisp
(import "@lykn/consl" consl)

(bind rx (regex "(?<year>\\d{4})-(?<month>\\d{2})-(?<day>\\d{2})"))
(bind m (rx:exec "2026-04-15"))
(consl:log-lines #a(m:groups:year m:groups:month m:groups:day))
;; → "2026", "04", "15"
```

### Named Groups with Destructuring

The match result's `groups` property works with Lykn destructuring:

```lisp
(import "@lykn/consl" consl)

(bind rx (regex "(?<year>\\d{4})-(?<month>\\d{2})-(?<day>\\d{2})"))
(bind (object (alias groups (object year month day)))
  (rx:exec "2026-04-15"))
(consl:log year month day)
```

This is where Lykn's destructuring (Ch 15) and regex interact productively — named captures flow directly into bindings.
