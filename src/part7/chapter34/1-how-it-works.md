## How the Shim Works

The compile-then-eval pipeline, in the browser.

### Step 1: Load the Shim

```html
<script src="lykn-browser.js"></script>
```

`lykn-browser.js` bundles the JS reader, the JS surface compiler, the JS kernel compiler, and astring. It registers a handler that runs on `DOMContentLoaded`.

### Step 2: Scan for Lykn Script Tags

The shim finds every `<script type="text/lykn">` tag on the page:

```javascript
document.querySelectorAll('script[type="text/lykn"]')
  .forEach(tag => {
    const source = tag.textContent;
    const js = lykn(source);    // compile
    (0, eval)(js);                // indirect eval in the global scope
  });
```

### Step 3: Compile and Execute

Each tag's `textContent` is compiled to JavaScript via the bundled compiler and executed by indirect `eval` in the global scope. The result can access browser globals such as `document`, `fetch`, and the native JavaScript `console`. A static ESM import cannot run inside that eval path; package-importing Lykn modules use the compiled ESM route instead.

### External Files

```html
<script type="text/lykn" src="app.lykn"></script>
```

The shim fetches the file, compiles it, and executes the result. This requires the page to be served (not opened as `file://`) because `fetch` doesn't work on local files.

### Compile, Not Interpret

The shim doesn't *interpret* Lykn. It compiles it to JavaScript and runs the JavaScript. It uses the bundled browser compiler and an eval execution path; package imports require the separate compiled ESM route. The Lykn compiler is a compiler, even in the browser.
