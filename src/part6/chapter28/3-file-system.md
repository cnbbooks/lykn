## File System Access

### Deno Native API

```lisp
(import "@lykn/consl" consl)

;; Read a text file
(bind content (await (Deno:read-text-file "config.json")))

;; Write a text file
(await (Deno:write-text-file "output.txt" content))

;; Read directory entries
(for-await-of entry (Deno:read-dir "src")
  (consl:log entry:name entry:is-file))
```

Deno's API is simple — `read-text-file` is always UTF-8, no encoding option needed.

### Node.js Compatibility

```lisp
(import "node:fs/promises" (read-file write-file mkdir))

(bind data (await (read-file "config.json" (obj :encoding "utf-8"))))
(await (write-file "output.txt" data))
(await (mkdir "dist" (obj :recursive true)))
```

Both work in Deno. The Deno native API is simpler; the `node:fs` API is compatible with Node.js documentation and code.

### Permissions

Deno requires explicit permission flags for file access:

```sh
deno run --allow-read=config.json --allow-write=output.txt app.js
```

Without the flags, noninteractive file operations can throw `NotCapable`. Explicit permissions prevent accidental file system access from untrusted code. You can grant broad access (`--allow-read`) or narrow it to specific paths (`--allow-read=src,config.json`).

### Optional filesystem macros

The local `@lykn/fs` companion supplies `read-file` and `write-file`.
It expands to calls on the caller's `Deno` binding. The generated program
needs the relevant Deno permissions and no runtime import of the macro or
its option parser. Direct Deno calls remain useful, especially when you
need the first-class promise returned by an async host operation.

In the Lykn source checkout, the opt-in manifest `fs-workspace.json`
selects `lib/named-options` and `lib/fs`. Stage them with the companion
producer. Supply approved absolute tool paths and their SHA-256 values,
the compiler source ID and the host platform. The approved esbuild source
ID is `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`.

```sh
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  lib/companion-producer/produce.lykn -- \
  "$PWD" fs "$COMPILER" "$COMPILER_SHA256" "$COMPILER_SOURCE" \
  "$ESBUILD" "$ESBUILD_SHA256" ea453bf687c8e5cf3c5f11aae372c5ca33be0c98 \
  "$PLATFORM" fs-workspace.json
```

The completed local package is under `target/fs/current/fs`. Its
`mod.lykn` is the macro entry. This staging command does not publish
a registry package. The source example `examples/surface/fs-read-file.lykn`
uses a qualified alias and reads the included text fixture.

```lisp,skip
(import-macros
  "../../target/fs/current/fs/mod.lykn"
  ((alias read-file fs:read-file)))
(console:log (fs:read-file :path "examples/surface/fs-read-file.txt" :mode :sync))
```

```sh
"$COMPILER" run --no-prompt --cached-only \
  --allow-read=examples/surface/fs-read-file.txt examples/surface/fs-read-file.lykn
```

The alias names the macro itself. Required `:path` and write `:data`
expressions are evaluated once in their written order. The literal
`:format` choices are `:text` and `:bytes`, defaulting to `:text`.
The literal `:mode` choices are `:sync` and `:async`, defaulting to
`:async`. Async expansion inserts `await` at the call site, so use it
at module level or in an explicitly async callable. A synchronous
read returns text or bytes directly. Unknown, duplicate and missing
options and dynamic selectors are expansion errors.

Writes default to `:if-exists :replace`, which uses the host's normal
create-or-replace behavior. `:if-exists :error` requests exclusive
creation and fails when the destination exists. Host errors propagate.
These operations provide no additional atomicity or durability guarantee.

For a byte copy, save the following as `examples/surface/copy-bytes.lykn`
in that same checkout. Use distinct input and output paths.

```lisp,skip
(import-macros "../../target/fs/current/fs/mod.lykn"
  ((alias read-file fs:read-file) (alias write-file fs:write-file)))
(bind bytes (fs:read-file :path (get Deno:args 0) :format :bytes :mode :sync))
(fs:write-file :data bytes :path (get Deno:args 1)
  :format :bytes :mode :sync :if-exists :error)
```

```sh
"$COMPILER" run --no-prompt --cached-only \
  --allow-read="$SOURCE" --allow-write="$DESTINATION" \
  examples/surface/copy-bytes.lykn -- "$SOURCE" "$DESTINATION"
```

The destination must be absent. Permission denial and an existing
destination remain observable host errors. For a structured text example,
see [JSON](../../part5/chapter25/2-json.html).
