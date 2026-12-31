# Language coverage

Each language folder of this library should have each function of the C header. When a language
does not have a function, the table below says why, in plain words. A function with no row here is
in the list `tools/language_gaps/LANGUAGE.txt`: it is not written yet, and a later task writes it.
The check `tools/check_language_functions.py` runs in the gate and reads this table.

| language | function | reason |
|---|---|---|

Change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in `tools/language_gaps/`: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join both sides:
this brings back lines of finished functions. A language with no gaps has no file.
