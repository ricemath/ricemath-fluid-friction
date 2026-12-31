I will add a searchable assistant catalog for the plain Python functions using repository documentation and specifications.
I will preserve the supplied checker and add package-resource and wheel coverage plus dedicated gate steps.
I will run focused tests only; the full gate is reserved for merge tests by the task instructions.
Read the API and packaging steps; the checker needs exported pyo3 builtins and dataclass result support. Added the failing Node acceptance test and started the prerequisite C library build.
The initial focused Node tests failed as expected before the checker/catalog existed. Built the C library; the adapted checker passes strict Ruff and discovers 43 plain API functions.
