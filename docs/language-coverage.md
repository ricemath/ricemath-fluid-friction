# Language coverage

Each language folder of this library should have each function of the C header. When a language
does not have a function, the table below says why, in plain words. A function with no row here is
in the list `tools/language_gaps.txt`: it is not written yet, and a later task writes it. The check
`tools/check_language_functions.py` runs in the gate and reads this table.

| language | function | reason |
|---|---|---|
