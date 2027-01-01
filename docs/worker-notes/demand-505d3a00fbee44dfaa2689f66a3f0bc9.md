I will inspect the existing wasm number forms and the retained declaration/coverage failures.
I will fix the generator or coverage lists within the authorized scope, preserving the plain API.
I will run focused wasm, consumer, generation, and lint checks; the full gate is reserved for the factory.
The wasm release build passed. Found stale 43-member assumptions in check-types.mjs and replay.mjs; I will update their explicit declaration-based coverage and run both checks.
The declaration check now passes for 43 plain members plus 129 forms; all 11 number-form tests and language coverage pass. I am adding negative regression checks so the revised coverage checks still reject omissions.
