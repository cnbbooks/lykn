## `type`: Defining Algebraic Data Types

A type names a family of cases. Each case can carry its own fields. The
family name also gives you a namespace for constructing its values.

### Constructing a value

```lisp
(type Reading
  Missing
  (Count :number value)
  (Amount :number value :string unit))

(bind result (Reading:Count 12))
(bind amount (Reading:Amount 2 "cm"))
(console:log result:tag result:value)
(console:log amount:tag amount:value amount:unit)
(console:log Reading:Missing:tag)
(console:log (=== Reading:Missing Reading:Missing))
```
```text
Count 12
Amount 2 cm
Missing
true
```

`Reading:Count` is a function that returns a fresh value with a named
`value` field. `Reading:Amount` takes its two fields in the order declared.
`Reading:Missing` has no fields. Read it directly, without
an extra pair of parentheses. Every read of that case from the same
namespace yields the same frozen value. Calling it as
`(Reading:Missing)` is a compile error.

When moving this example from the old flat spelling, change `(Count 12)`
to `(Reading:Count 12)` and `Missing` to `Reading:Missing`. A constructor
can also leave its namespace as an ordinary function value.

```lisp
(type Reading (Count :number value))

(bind make-count Reading:Count)
(bind reading (make-count 12))
(console:log reading:value)
```
```text
12
```

Fields need type annotations. Use `:any` when a field can carry any value.
Checked builds verify annotated payloads when a fielded constructor runs.
Lykn checks the argument
count of a direct qualified call during compilation, including when you
request a stripped build. A detached constructor follows ordinary function
call rules.

### Same case name, different owner

```lisp
(type Reading (Count :number value))
(type Inventory (Count :number value))

(bind reading (Reading:Count 12))
(bind inventory (Inventory:Count 12))
(set! inventory:value 13)
(console:log reading:tag reading:value)
(console:log inventory:tag inventory:value)
```
```text
Count 12
Count 13
```

The two values have the same visible tag, `Count`, and each carries its
family's identity. A namespace is shallow-frozen and a value's tag stays
fixed. Fields on a value with a payload remain writable. An ordinary object
with a matching tag and fields has only that visible data.

### A field check at construction

```lisp
(type Reading (Count :number value))

(try
  (bind result (Reading:Count "twelve"))
  (console:log result:value)
  (catch error
    (console:log error:name)))
```
```text
TypeError
```

The call has the right number of arguments. Its field fails the runtime type
check in a checked build. If you save this as `reading.lykn` and compile it
with `lykn compile --strip-assertions reading.lykn -o reading.js`, then run
`lykn run reading.js`. The example prints `twelve`. Stripping removes the
runtime check and leaves the constructor's data representation in place.

### Checking a named annotation

For a local type that uses qualified cases, a named annotation checks the
family of a value at a binding, a function boundary, or a constructor field.
In this example, `:reading` refers to the same family as `:Reading` because
`reading` is an immutable alias of the namespace.

```lisp
(type Reading Missing (Count :number value))
(type Inventory (Count :number value))
(bind reading Reading)

(func describe :args (:reading item) :returns :string
  :body
  (match item
    ((Reading:Count value) (template "reading " value))
    (Reading:Missing "missing")
    (_ "outside Reading")))

(bind sample (Reading:Count 12))
(console:log (describe sample))

(try
  (console:log (describe (Inventory:Count 12)))
  (catch error (console:log "foreign count" error:name)))

(set! sample:value "twelve")
(try
  (console:log (describe sample))
  (catch error (console:log "changed count" error:name)))
```
```text
reading 12
foreign count TypeError
changed count TypeError
```

The argument check first confirms that the value belongs to `Reading` and
has a declared case. It then checks the immediate fields of that case.
The inventory count and the reading share the visible tag `Count`.
The inventory count carries the `Inventory` family's identity. The changed
sample still belongs to `Reading`, and its `value` field now fails the
numeric check. These checks are shallow. An immediate field annotated with
another qualified ADT is checked for its family and case.

Save this example as `named-reading.lykn` to try both modes. Compile with
`lykn compile --strip-assertions named-reading.lykn -o named-reading.js`
and run `lykn run named-reading.js`. The output becomes `reading 12`,
`outside Reading`, and `reading twelve`. Stripping assertions leaves the
qualified match in place, so the inventory count still takes the fallback.
