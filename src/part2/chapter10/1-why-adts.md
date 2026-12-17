## Why Algebraic Data Types?

Before syntax, motivation. The reader has just learned `if`, `switch`, and `try`/`catch`. Here are the problems those tools can't solve.

### The Falsy Problem

```javascript
// JavaScript: did the function find a user?
const user = findUser(id);
if (user) {
  greet(user);
} else {
  redirect();
}
```

This looks reasonable. It's also wrong. If `findUser` returns `0` (a valid user ID), the truthiness check fails. If it returns `""` (a valid but empty username), the truthiness check fails. JavaScript's `if` conflates "no value" with "falsy value" — six different things that are `false`, and the code can't distinguish between them.

### The Exception Problem

```javascript
// JavaScript: did the API call succeed?
try {
  const data = fetchData(url);
  process(data);
} catch (e) {
  handleError(e);
}
```

What if `process()` throws? The `catch` catches that too. The error handler intended for fetch failures is now handling processing bugs. JavaScript's `try`/`catch` conflates "expected failure" (network error) with "unexpected bug" (null dereference in `process`).

### The Solution

An explicitly declared local family makes the possible cases visible:

```lisp
(type Option
  (Some :any value)
  None)
```

`Option:Some` means "I have a value." `Option:None` means "I don't." The
family is local to this source unit; these constructors are not supplied by an
automatic prelude. On a fresh local constructor subject, the native compiler
checks that unguarded rows cover the declared family. Inputs from an open
boundary need an explicit fallback.

```lisp
(type Option
  (Some :any value)
  None)

(match (Option:Some 0)
  ((Option:Some user) (greet user))
  (Option:None (redirect)))
```

The handlers stand for functions in the surrounding application; this fence
is a pattern excerpt with its local owner declared.

Here the fresh subject establishes `Option`, so omitting `Option:None` is a
compile-time coverage error. A match on an arbitrary result needs its own
fallback; the arm spellings alone do not establish the subject's owner.

This is where BugAID's research pays off: "dereferenced non-values" is the #1 bug pattern across 105,133 commits. `Option` eliminates it by construction. You can't dereference a `None` because `match` won't let you reach the `Some` branch without also handling the `None` branch.
