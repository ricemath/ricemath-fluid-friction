# Language coverage

Each language folder of this library should have each function of the C header. When a language
does not have a function, the table below says why, in plain words. A function with no row here is
in the list `tools/language_gaps/LANGUAGE.txt`: it is not written yet, and a later task writes it.
The check `tools/check_language_functions.py` runs in the gate and reads this table.

| language | function | reason |
|---|---|---|
| go | method_count | the name is `len(Methods())` |
| go | method_name | the name is `Method.Name()` |
| go | status_input | the name is `InvalidInputError.Name`; Go returns a typed error with the input name instead of an encoded C status position. |
| java | pipe_pressure_drop | The scalar Java binding exposes the constituent calculations; its coverage test and README exclude the compound C result record. |
| matlab | pipe_pressure_drop | The MEX value dispatcher returns numeric arrays from scalar C outputs; the compound C result record is excluded by the language guide. Use the constituent calculations. |
| r | pipe_pressure_drop | The vectorized R binding returns numeric vectors from scalar C outputs; the compound C result record is excluded by the README. Use the constituent calculations. |

Change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in `tools/language_gaps/`: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join both sides:
this brings back lines of finished functions. A language with no gaps has no file.
