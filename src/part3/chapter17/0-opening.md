## The Knights Who Say "Ni!" (Preview)

"We are the Knights Who Say 'Ni!'" announces the tallest Knight. "And we demand... a resolved Promise!"

The developer shifts uncomfortably. "I... I can't resolve it right now. It's still pending."

"THEN YOU MUST AWAIT!"

"I am awaiting! But the network—"

"NI!"

The developer wraps the call in `try`/`catch`. The Promise rejects. The Knights flinch.

"NI! NI! NI! An unhandled rejection!"

"It's *handled*," the developer says, showing the catch block. "This handler
logs the rejection and returns `null`. If I want expected failures as `Result`
data, I must declare that local family and explicitly return `Result:Err`."

The Knights examine the error handling. The rejection has not become a value
from an automatic prelude. A declared local Result can carry it to a caller's
qualified `match`; without that choice, the handler's `null` return is still
just a JavaScript value. No unhandled rejections. No silent failures.

"Bring us... ANOTHER Promise!" says the head Knight. "One that resolves with a shrubbery!"

The developer sighs and adds another `await`.
