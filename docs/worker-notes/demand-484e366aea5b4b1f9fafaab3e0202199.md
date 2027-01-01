I will inspect the scope selector and its tests against the five acceptance criteria.
I will keep the merge gate unchanged and add focused regression coverage before fixing gaps.
I will run focused checks only, as this session forbids the whole gate.
The existing selector misses tests, general documentation, and language-owned support files; its self-test only checks a few language cases. I will extend that self-test first.
The first mw-test invocation treated the Python self-test arguments as Cargo arguments; I corrected it to the existing Rust wrapper. Regression cases now cover all five criteria, including unknown files and dependency closure.
The Rust wrapper reproduced the expected failures. The selector now classifies documentation, Rust tests and language support files, closes dependency chains, and retains repository-wide lint/name checks. I am checking the emitted shell and Rust-only selection next.
The focused Rust test passes in 2.83 seconds. Inspecting the scoped output found an unrelated Python test retained by shared setup; I am isolating that setup and adding an assertion that unrelated binding tests are absent.
Review text now exposes gate-part titles while preserving each part's subshell; the merge gate file is unchanged. Notebook checks are correctly treated as Python steps. I added assertions for unrelated binding steps as well as required steps.
The selector now distinguishes build-folder writes from reads and excludes subshell-local definitions from later setup dependencies. Focused lint is clean; the strengthened self-test checks isolated step omission and actual-gate shell syntax for every language.
The real-gate tests pass in about 3 seconds; unrelated binding tests are omitted, while the shared number-form check retains its required wasm build. I added a Rust regression test for the no-review-base whole-gate fallback and will run final focused validation.
