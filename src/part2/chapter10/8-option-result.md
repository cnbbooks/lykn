## Two Questions for `Option` and `Result`

Did we find one? Did the operation succeed? Let's give each question
its own type. We'll declare the cases locally. The current compiler
knows some prelude names during analysis, but that doesn't put a
constructor called `Some` in the running program.

### `Option` Replaces Nullable Values

```lisp,run
(type Option (Some :string name) None)
(bind users (new Map))
(users:set "abc" "Alice")

(func find-user
  :args (:string id)
  :returns :Option
  :body
  (if (users:has id) (Option:Some (users:get id)) Option:None))

(match (find-user "abc")
  ((Option:Some name) (console:log (template "Hello, " name)))
  (Option:None (console:log "not found")))
```

Try an empty name. The map still has that key, so the lookup returns
`(Option:Some "")`. Try a missing key and we get `Option:None`.

### `Result` Replaces Try/Catch for Expected Failures

```lisp,run
(type Result (Ok :number port) (Err :string reason))
(func parse-port
  :args (:string input)
  :returns :Result
  :body
  (bind port (Number input))
  (if (and (Number:is-integer port) (> port 0) (<= port 65535))
    (Result:Ok port)
    (Result:Err "Expected a port from 1 to 65535")))

(match (parse-port "8080")
  ((Result:Ok p) (console:log "port" p))
  ((Result:Err e) (console:log "error" e)))
```

Try `"70000"`. The caller gets a reason it can show the person editing
the configuration. Both cases take the normal route back to the caller.
An exception would unwind the stack until it reached a handler. You get
to decide which failures belong in your function's contract. Here we've
made an invalid port an ordinary outcome that the caller can handle.

### A question the value can't answer

What can an `Ok` tell us about an error that never happened? Try the
[parameterized types preview](8a-parametric-types.html). It starts from
explicit local declarations and follows a configuration file and a web
request through the cases.
