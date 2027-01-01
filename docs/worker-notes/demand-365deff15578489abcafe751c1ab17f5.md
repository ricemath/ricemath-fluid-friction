Continue the existing C number forms implementation without changing its plan.
Inspect the retained Python formatting and Java coverage failures and correct their causes.
Run focused language checks, C number-form tests, and applicable lint checks; leave the full gate to the factory.
Record test evidence for every acceptance criterion and report any checks unavailable here.

Focused checks: Python lint and both number-form generators pass; mw-test rejected its generated cargo arguments, so retrying one test path. Java coverage now accounts for 179 exports and requires the documented reason.

Java CoverageTest passes for 179 exports; javac -Xlint:all -Werror and javadoc -Xdoclint:all pass. Python Ruff check and format pass. mw-test fails before executing tests, so focused direct commands are in progress.

Focused runtime checks need the C shared library, which is absent in this fresh checkout; building the release C library before rerunning Python and Java replay tests.

C checks passed: 405 generated number-form tests, 3 boundary/coverage tests, 4 fixture replay tests and 5 record tests; C clippy with warnings denied passed. Merged duplicate C Number types sections into one section, preserving both explanations.

Python test_pressure.py passes all 7 tests after building the C library. PHP, Kotlin, Swift and keep generators --check pass; C99 number-form syntax and check_pages pass. Java focused replay suite is completing.

Java replay exposed the matching README coverage failure for colebrook_ratio; updated ReadmeTest to require the same documented, plain-function-backed number-form exception. Rerunning all Java test classes.

All eight Java test classes now pass, including README coverage. Existing Java fixture replay remains bit-compatible; final documentation and generation checks are running.

Final: fixed Java export and README coverage for the new C forms, documented the exclusions, and consolidated the C number-type section. Focused C tests (417 total), Python pressure tests (7), all eight Java classes, C ABI examples, generators, fmt, C clippy, lint standard/self-test, Ruff and page checks pass. Full gate and workspace-wide tests were intentionally left to the factory under the session rules.
