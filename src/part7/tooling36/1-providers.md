### Share only when you mean to

Local source use needs no registry. If you choose to share a provider, choose a
JSR namespace you own, keep its root import pin exact, and select a public
export key explicitly. `lykn dist` generates the package descriptor from the
metadata and copies declared assets; the provider's real `deno.lock` comes from
the normal source workflow. Commit source, configuration and that lock before
the normal publishing command. No package is published by this walkthrough.

A package consumer uses its root `project.json` import map for one exact JSR
pin and registers the package provider with an explicit `runtimeArgs` policy.
`lykn plugin prepare` generates the consumer's `lykn.plugins.lock.json` and
verified cache from actual registry metadata. Frozen or offline preparation
requires the selected import alias's matching committed pin and entrypoint,
admitted graph state (a null graph is valid for a dependency-free package),
verified local package generation and required Deno dependency material. A warm
global `DENO_DIR` or another alias's graph is not enough. An online repeat can
restore missing prepared state; corrupt selected cache refuses rather than
silently refetching it. Never invent the tool lock or a claim that a placeholder
package exists.

`--dry-run` may read bounded public metadata, but it writes no persistent
consumer cache, tool lock or manifest and does not preflight the package graph.
A normal registry add verifies the package files and prepares the selected
graph, commits the tool lock, then activates the import and command in
`project.json`. Prepared package files or cache may remain if a later step fails;
the new command remains inactive until manifest activation commits. If the lock
commit succeeds but parent-directory sync fails, the command returns nonzero
with a `COMMITTED` durability warning and stops before manifest activation: a
new command is inactive, while an identical registration that was already
active remains active. Do not describe this multi-file operation as
all-or-nothing.

For local development against an already registered package command,
`lykn plugin link NAME PROVIDER_PROJECT` selects a source project whose package
identity and selected export match the registration; an unrelated local plugin
is not a substitute. `lykn plugin link` then uses the local source selection;
`lykn plugin unlink NAME` returns to the package registration. Together, all
repeated `--runtime-arg=ARG` values supplied to one `link` command form the
complete replacement permission vector for that local selection; they do not
add to the committed vector, and the last flag does not replace the earlier
supplied values. Supplying only a read grant therefore also removes any prior
env grant, so provide the complete policy the local command needs. Link does
not build or run the provider, and neither link nor unlink changes the
committed package pin or tool lock. The version-pinned
[CLI guide](https://github.com/lykn-lang/lykn/blob/08a20a1aa6da782d01c17244377a4d8a60f3e698/docs/guides/15-lykn-cli.md)
and [plugin examples](https://github.com/lykn-lang/lykn/tree/08a20a1aa6da782d01c17244377a4d8a60f3e698/examples/plugins)
are earlier v1/manual references. They do not describe the local v2 source
metadata shown in this chapter; use them for package and manual-override
background only.

The security boundary is worth keeping in view: a provider is trusted code.
Runtime grants constrain its invocation, not the provider build. Plugin
discovery stays explicit; core names remain protected; errors and numeric
statuses remain observable. Under `buildPolicy: "existing"`, existing output
is checked but is not proven fresh against source edits; rebuild it explicitly.
Deno 2.9.6 also has an observed limitation with comma-containing scoped
permission paths ([deno#37114](https://github.com/denoland/deno/issues/37114)).
Keep grants narrow and do not work around that limitation by granting a wider
directory.

