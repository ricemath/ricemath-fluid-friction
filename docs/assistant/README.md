# Assistant catalog

`functions.json` describes the 43 plain functions exported by `pyrmathfluidfriction`.
The `_f32` forms belong to their base entries. Imported helpers, classes and constants
are not function entries. `library` is the installed Python package name.

Summaries describe quantities in plain words. The other names include spreadsheet
names from the Excel user page. The five groups follow the function documentation.
`whole_task` means the call answers the quantity requested in its summary; it does
not mean that it includes fittings, pump efficiency or other pipe-system losses.
All the listed functions answer their stated question in one call.

Inputs and outputs use SI units. `1` denotes a pure number; `none` marks the text
label for the flow regime. Hydraulic diameters also work with any consistent length
unit, as the method page explains. The SI examples use metres.
`source` is a work key from `docs/bibliography/`, or `derivation` for a method derived
in this library. The bibliography records which original works were read directly
and which were cited through another work. The catalog introduces no new citations.

The example arguments follow the function pages and specifications. Their results
are written by the checker through the Python package, rather than entered by hand.
`pipe_pressure_drop` returns an object of its nine fields, including the regime label.
The documented pressure drop for its example is about 13098.2 Pa; `one_phase_dp` gives
about 63.43 Pa for its example, and `darcy_weisbach` gives about 100 Pa.

To regenerate the results and the identical package resource with a built C library:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidfriction --write
```

To check missing entries, wrong results, the 43 search questions and the package copy:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidfriction --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidfriction
PYTHONPATH=python node --test tests/assistant.mjs
```

The gate repeats the Node tests with its installed wheel interpreter, with the
checkout Python path and C-library override unset. This opens `assistant.json`
through `importlib.resources.files("pyrmathfluidfriction")` and checks every byte
against the documentation catalog. Both ctypes functions and pyo3 builtins are
checked with the same examples and search questions.
