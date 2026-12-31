## Deployment Patterns

Lykn's compiled output is standard JavaScript. Any JavaScript deployment mechanism works. This section is brief because it should be — deployment is the least Lykn-specific part of the entire pipeline.

### CLI Tool

Deno can compile JavaScript to a self-contained binary. No Deno installation required on the target machine.

```bash
deno compile --allow-read --output mdify target/lykn/build/mdify/mod.js
```

The reader will build exactly this in Ch 42 — a Markdown-to-HTML converter called `mdify`. The compiled binary includes the Deno runtime, so it runs anywhere without dependencies.

### Server

Two options: Deno Deploy for managed hosting, or self-hosted with the Deno runtime.

```bash
# Deno Deploy — managed, edge-distributed
deployctl deploy --project=shortn target/lykn/build/shortn/mod.js

# Self-hosted — just run it
deno run --allow-net --allow-read target/lykn/build/shortn/mod.js
```

The reader will build this in Ch 43 — a URL shortener called `shortn`. The deployment is the same as any Deno server deployment, because the compiled output is the same as any Deno server code.

### Browser App

For the complete Chapter 44 deployment example, compile the three files
and copy the HTML as shown in Building for Deployment. From the producer
directory, copy the whole site to the separate consumer.

```bash
mkdir -p ../consumer/target/site
cp -R target/site/. ../consumer/target/site/
```

The copied tree preserves the HTML, relative module imports and accompanying
declarations. See [Building for Deployment](../../part8/chapter38/6-deploy.html)
for the explicit file compilation and separate consumer recipe in Chapter 44.
Workspace staging carries runtime configuration and serves a different purpose
from copying a browser's static assets.

### The Pattern

All three deployment targets share the same upstream pipeline: check, compile, lint, test, verify documentation. The only difference is the final step — what you do with the JavaScript under `target/lykn/build/` or the package staging under `target/lykn/dist/`. A CLI tool compiles to a binary. A server runs on Deno. A browser app ships as static files. The pipeline doesn't care which one you choose.

<a id="portable-workspace-staging"></a>

## Workspace staging continued

The complete [portable workspace exercise](../../part7/tooling35/2-portable-workspace.html)
in Chapter 35 follows the root and member mappings through a relocated build.

<a id="local-package-payloads"></a>

## Package payloads continued

Chapter 35's [local package payload exercise](../../part7/tooling35/3-local-payloads.html)
checks public exports and a private subpath in a separate consumer.
