## The Field That Wasn't There

> **Design preview.** These examples build on the proposed
> [parameterized types](8a-parametric-types.html). They describe the intended
> checks. The current compiler can't enforce them yet.

You're reading a configuration file. The server has a sensible default
timeout. You'd like to use it when the writer leaves that field out.

```json
{"host": "api.example.org", "port": 443, "timeout": 30000}
```

Delete the last field. Now put it back and set it to `null`. Are those
two instructions to the server the same? Some applications say yes.
We'll say no. An omitted timeout requests the default. An explicit
timeout must be a finite number of milliseconds. A later validation
step can impose a range.

```lisp,skip
(type DecodeError
  (MissingField :string field)
  (NullField :string field)
  (InvalidField :string field :string expected))

(type Config
  (ServiceConfig :string host :number port (:Option :number) timeout))

(func decode-timeout
  :args (:object document)
  :returns (:Result (:Option :number) :DecodeError)
  :body
  (cond
    ((not (Object:has-own document "timeout"))
      (Result:Ok Option:None))
    ((= document:timeout null)
      (Result:Err (DecodeError:NullField "timeout")))
    ((not (Number:is-finite document:timeout))
      (Result:Err (DecodeError:InvalidField "timeout" "finite number")))
    (:else
      (Result:Ok (Option:Some document:timeout)))))
```

Our input here is a freshly parsed JSON object, already checked to exclude
arrays and null. It has ordinary data properties. For arbitrary JavaScript
objects, get the property once and validate that snapshot. A getter can
give a different answer the second time.

| Fields presented to this decoder | Outer answer | What was inside? |
| --- | --- | --- |
| `{}` | `Ok` | `None`, use the default |
| `{"timeout": 30000}` | `Ok` | `Some 30000` |
| `{"timeout": 0}` | `Ok` | `Some 0`, preserve the explicit choice |
| `{"timeout": null}` | `Err` | `NullField "timeout"` |
| `{"timeout": "30s"}` | `Err` | `InvalidField "timeout" "finite number"` |

Here's a wonderfully uninformative expression.

```lisp,skip
(Result:Ok Option:None)
```

There's no number in sight. There's no error either. Yet the return
annotation supplies both. Start outside with `Result`. An `Ok` must carry
its first argument, `(:Option :number)`. Work inwards. Now we know which
`None` we mean. The same reasoning works for an `Err` that contains no
success value.

What happened to `MissingField`? Omit the required `host` and the complete
decoder will need it. The timeout decoder can never produce it by
following the policy above.

### Four people who can say no

Imagine four little functions, each very good at one job. Read across
a row for its contract. Read down the middle to follow a successful file.

| Function and input | Successful value | Reason to stop |
| --- | --- | --- |
| `read-text` takes `:string` | `:string` | `:FileError` |
| `parse-json` takes `:string` | `:JsonValue` | `:ParseError` |
| `decode-config` takes `:JsonValue` | `:Config` | `:DecodeError` |
| `validate-config` takes `:Config` | `:Config` | `:ValidationError` |

Their return annotations, in that order, are
`(:Result :string :FileError)`, `(:Result :JsonValue :ParseError)`,
`(:Result :Config :DecodeError)` and `(:Result :Config :ValidationError)`.
Here `JsonValue` and the error types stand for types supplied by the
application's adapters. Each adapter translates its expected failures
into values. A thrown exception won't turn itself into an `Err`.

Our caller wants to know **which file** and **which step** failed.
Let's keep the original cause, too.

```lisp,skip
(type ConfigError
  (ReadFailure :string path :FileError cause)
  (ParseFailure :string path :ParseError cause)
  (DecodeFailure :string path :DecodeError cause)
  (ValidationFailure :string path :ValidationError cause))

(func load-config
  :args (:string path)
  :returns (:Result :Config :ConfigError)
  :body
  (match (read-text path)
    ((Result:Err cause)
      (Result:Err (ConfigError:ReadFailure path cause)))
    ((Result:Ok text)
      (match (parse-json text)
        ((Result:Err cause)
          (Result:Err (ConfigError:ParseFailure path cause)))
        ((Result:Ok document)
          (match (decode-config document)
            ((Result:Err cause)
              (Result:Err (ConfigError:DecodeFailure path cause)))
            ((Result:Ok config)
              (match (validate-config config)
                ((Result:Err cause)
                  (Result:Err (ConfigError:ValidationFailure path cause)))
                ((Result:Ok checked)
                  (Result:Ok checked))))))))))
```

Run your finger down the left edges. Every step to the right buys us one
new fact. We have text. We have JSON. We have a configuration. Finally,
we have a configuration that satisfies the application's rules. A valid
JSON string is still a perfectly dreadful port number.

Now imagine a comma missing from the file. Reading succeeds. Parsing
stops. Neither decoding nor validation runs. Change just the parser's
error arm to this tempting abbreviation.

```lisp,skip
((Result:Err cause) (Result:Err cause))
```

Here's the diagnostic we'd like to see when we try it.

```text
Incompatible error type in Result:Err

  Expected  ConfigError
  Found     ParseError from parse-json

  The enclosing function load-config returns
    (:Result :Config :ConfigError)

  Try wrapping the error with
    (ConfigError:ParseFailure path cause)
```

Both lines say `Err`. The payload explains the mistake. Wrapping the cause in
`(ConfigError:ParseFailure path cause)` repairs the relationship and
puts the filename back into the report.

If you only need the path when opening a file fails, here's a smaller
alternative. In that version the parser arm would wrap its error with
`(ConfigError:ParseFailure cause)`. The other two later arms would also
drop the path. We'll keep the richer version for the rest of the chapter.

```lisp,skip
(type ConfigError
  (ReadFailure :string path :FileError cause)
  (ParseFailure :ParseError cause)
  (DecodeFailure :DecodeError cause)
  (ValidationFailure :ValidationError cause))
```

There is a lot of repeated plumbing here. Keep the long version handy.
It gives us a way to check [a version with less nesting](8d-callable-relationships.html).
First, let's see what happens when the missing thing lives on a server.
