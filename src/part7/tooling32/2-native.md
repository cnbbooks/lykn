## Native npm addons with `lykn add`

Lykn authors write ESM-oriented source and run it with Deno. A dependency can
still use Node-API compatibility and load a native library. This example uses
Turso 0.8.4 with a local database. It needs no hosted account or service.

Create a disposable project and enter it.

```sh
lykn new native-demo
cd native-demo
```

In the owning `project.json`, set the top-level `"nodeModulesDir": "auto"`
property alongside the existing fields. Keep the workspace and imports.
A native addon may need this local layout. Run the add from the project.

```sh
lykn add npm:@tursodatabase/database@0.8.4
mkdir -p packages/native-example
```

Inspect the bare and slash entries in `project.json` and the resulting
`deno.lock` and `node_modules`. Add prepares the raw owner configuration.
If preparation fails after the import is written, correct the cause and retry.
There is no need to create a symlink or run an npm executable.

A source-checkout scaffold can also create a nonempty `project.local.json`
for the local testing package. Inspect it before running. For this disposable
example, if the scaffold generated that testing overlay and you want to follow
the raw-config commands, save its bytes outside the project and remove only
that generated file. Ordinary projects may have no overlay. Keep any existing
development overrides you need and use the effective-config path described
below instead.

Save the following complete program as `mod.lykn` in the `native-example`
directory under `packages`.
The fixed row makes the result easy to check. The separate verify mode only
opens an existing database and queries it.

```lisp
;; Embedded Turso persistence smoke test. Run from the project root.
(import "@tursodatabase/database" (connect))

(func assert-person
  :args (:array rows)
  :returns :boolean
  :body
  (if (not (= rows:length 1))
    (throw (new Error
      (template "Expected exactly one saved person; got " rows:length))))
  (bind person (get rows 0))
  (if (not (and (= person:id 1)
                (= person:name "Sofie")
                (= person:answer 42)))
    (throw (new Error
      (template "Unexpected saved person: " (JSON:stringify person)))))
  true)

(async
  (func query-person
    :args (:object db)
    :returns :array
    :body (await (db:all "SELECT id, name, answer FROM lykn_smoke ORDER BY id"))))

(async (func create-and-query
  :args (:string path)
  :returns :boolean
  :body
  (bind db (await (connect path)))
  (try
    (await (db:exec
      "CREATE TABLE IF NOT EXISTS lykn_smoke (id INTEGER PRIMARY KEY, name TEXT NOT NULL, answer INTEGER NOT NULL)"))
    ;; Parameters carry values; the SQL contains no interpolated user data.
    (await (db:run
      "INSERT INTO lykn_smoke (id, name, answer) VALUES (?, ?, ?) ON CONFLICT (id) DO UPDATE SET name = excluded.name, answer = excluded.answer"
      1 "Sofie" 42))
    (bind rows (await (query-person db)))
    (assert-person rows)
    (console:log "PASS create, insert and query:" rows)
    true
    (finally (await (db:close))))))

(async (func reopen-and-query
  :args (:string path)
  :returns :boolean
  :body
  ;; A verifier must neither create a missing database nor write seed data.
  (bind db (await (connect path (obj :readonly true :fileMustExist true))))
  (try
    (bind rows (await (query-person db)))
    (assert-person rows)
    (console:log "PASS reopen existing database read-only:" rows)
    true
    (finally (await (db:close))))))

(bind mode (?? (get Deno:args 0) "smoke"))
(bind path (?? (get Deno:args 1) "target/turso-smoke.db"))
(if (not (or (= mode "smoke") (= mode "verify")))
  (throw (new Error "Usage: mod.lykn [smoke|verify] [database-path]")))

(console:log "Runtime:" Deno:version)
(console:log "Database:" path)
(if (= mode "smoke")
  (await (create-and-query path)))
(await (reopen-and-query path))
(console:log "PASS" mode)
```

On the measured macOS ARM64 setup, inspect the selected file from the project
root. On another platform, inspect the package's optional dependencies, loader
branch and actual installed file before choosing a grant.

```sh
file ./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node
```

For a raw configuration on that setup, run the example with the exact native
file. The three environment permissions let the loader read those names.
Leave the variables unset for the ordinary run.

```sh
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write \
  --allow-read=./node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- smoke target/native01.db
```

The program prints the saved row and reopens it read-only. Verify in a fresh
process with the lock frozen. An absent database should fail without creating
one.

```sh
lykn run --no-prompt --cached-only --frozen --deny-net --deny-run --deny-write \
  --allow-read=./node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- verify target/native01.db
```

### Local overlays and native trust

With no nonempty local imports overlay, `lykn run` passes the raw
`project.json` to Deno. With an overlay, Lykn writes
`target/lykn/project.effective.json`, rebases relative imports and drops the
workspace field. Deno can prepare a separate `target/lykn/node_modules` and
`target/lykn/deno.lock` beside that config. The add still edits and prepares
the raw owner. Inspect both configurations and locks. Use the actual selected
file in the effective tree and scope read access to its loader root. On the
measured setup the corresponding run is

```sh
lykn run --no-prompt --cached-only --deny-net --deny-run --deny-write \
  --allow-read=./target/lykn/node_modules \
  --allow-env=NAPI_RS_NATIVE_LIBRARY_PATH,NAPI_RS_ENFORCE_VERSION_CHECK,NAPI_RS_FORCE_WASI \
  --allow-ffi=./target/lykn/node_modules/.deno/@tursodatabase+database-darwin-arm64@0.8.4/node_modules/@tursodatabase/database-darwin-arm64/turso.darwin-arm64.node \
  packages/native-example/mod.lykn -- smoke target/overlay01.db
```

Use the same effective scopes with `--frozen` and `verify` for a fresh
read-only check. A grant for the raw file does not cover the effective file.

A missing import mapping fails during module resolution. A missing selected
binary can produce `MODULE_NOT_FOUND`; a denied environment read names the
variable, and a present file without FFI permission produces a permission
cause. Inspect the loader's cause chain when it reports a generic optional
dependency error. Avoid following its generic npm-install suggestion or
setting loader bypass variables.

Trusting a native library admits code with the process's operating-system
privileges. Deno's read/write scopes do not sandbox subsequent native system
calls. The example can create its local database with `--deny-write` because
the library performs that I/O. The verifier explicitly uses the library's
`readonly` and `fileMustExist` options. Keep database sidecars, including WAL
files, with the database while inspecting it. This example establishes the
measured local setup, with a warm cache, and makes no portability or production
backup guarantee.

