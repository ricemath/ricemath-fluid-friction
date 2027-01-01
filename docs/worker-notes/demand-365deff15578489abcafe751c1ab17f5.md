Continue the existing C number forms implementation without changing its plan.
Inspect the retained Python formatting and Java coverage failures and correct their causes.
Run focused language checks, C number-form tests, and applicable lint checks; leave the full gate to the factory.
Record test evidence for every acceptance criterion and report any checks unavailable here.

Focused checks: Python lint and both number-form generators pass; mw-test rejected its generated cargo arguments, so retrying one test path. Java coverage now accounts for 179 exports and requires the documented reason.

Java CoverageTest passes for 179 exports; javac -Xlint:all -Werror and javadoc -Xdoclint:all pass. Python Ruff check and format pass. mw-test fails before executing tests, so focused direct commands are in progress.

Focused runtime checks need the C shared library, which is absent in this fresh checkout; building the release C library before rerunning Python and Java replay tests.
