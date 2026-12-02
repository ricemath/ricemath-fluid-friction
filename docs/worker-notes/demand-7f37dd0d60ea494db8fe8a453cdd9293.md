Implement the Excel TypeScript engine, dispatcher, pressure-drop functions, and offline gate steps.
Read repository rules and wrapper contracts before implementation; write dispatch tests first.
Keep all existing gate steps intact and restrict changes to the named paths plus this required record.
Run focused Node and lint checks, then the full gate; record Excel step timings for the launcher commit.
Dispatch tests written first and confirmed failing on missing engine.ts; wrapper and Rust pressure contracts reviewed. Implementing engine and configs next.
Engine, four functions, strict configs, and all six Excel gate steps added. Initial tests failed as expected; checking types and building wasm for focused tests.
