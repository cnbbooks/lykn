## Tis But a Server

The second grail has been found. An HTTP server — ~300 lines of Lykn, running on port 8080, storing data in Deno KV, handling errors with proper status codes, serving CORS headers for the browser.

"We've built a server!"

The Black Knight nods approvingly. "And now?"

"A browser app that uses it."

"TIS BUT A SCRATCH!"

The final project, shortn-ui in Chapter 44, consumes this server’s API. Keep its port and response shapes in view as the browser joins the quest.
