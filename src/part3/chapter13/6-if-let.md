## Conditional Binding: `if-let` and `when-let`

Pattern-based conditional binding. Bind a value and branch based on whether a pattern matches. Uses the same pattern system as `match` (Ch 10). Unlike ordinary `let`, `if-let` runs only the matching branch and gives its name only that branch's scope.

### `if-let` — With an Else Branch

```lisp
(type Option (Some :any value) None)
(bind found (Option:Some "Ada"))
(if-let ((Option:Some user) found)
  (console:log "found" user)
  (console:log "not found"))
```

The case pattern resolves through the local `Option` owner. Its match checks
the declared family and case; a matching `tag` string on an unrelated object
is not enough.

### `when-let` — No Else Branch

```lisp
(type Result (Ok :string value) (Err :string message))
(bind reply (Result:Ok "loaded"))
(when-let ((Result:Ok data) reply)
  (console:log "loaded" data))
```

If the pattern doesn't match, nothing happens. No else branch, no fallback.

### Three Pattern Types

**Qualified ADT case** — name the owner and case:

```lisp
(type Lookup (Found :string value) Missing)
(type Remote (Found :string value))

(bind local (Lookup:Found "local"))
(bind remote (Remote:Found "remote"))
(if-let ((Lookup:Found value) local)
  (console:log "local" value)
  (console:log "local fallback"))
(if-let ((Lookup:Found value) remote)
  (console:log "matched" value)
  (console:log "foreign owner fallback"))
```

The second `if-let` falls through even though both families have a case named
`Found`.

**Simple binding** — lowercase triggers nil check:

```lisp
(if-let (config (load-config))
  (start-with config)
  (start-default))
```

This binds `config` if `(load-config)` is not null/undefined. The qualified
`Lookup:Found` pattern is a declared case; capitalization alone does not
establish constructor identity.

**Structural** — `obj` pattern checks properties:

```lisp
(if-let ((obj :data d) response)
  (process d)
  (handle-error response))
```

### The Convenience

`if-let` is a convenience over `match` for the common pattern of "unwrap or fallback." For complex multi-way dispatch, use full `match`. For quick one-pattern checks, `if-let` reads cleaner.
