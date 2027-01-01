# Language coverage

Each language folder of this library should have each function of the C header. When a language
does not have a function, the table below says why, in plain words. A function with no row here is
in the list `tools/language_gaps/LANGUAGE.txt`: it is not written yet, and a later task writes it.
The check `tools/check_language_functions.py` runs in the gate and reads this table.

| language | function | reason |
|---|---|---|
| ada | method_name | the name is Generic_Dispatch.Name |
| ada | status_input | the name is Errors.Error.Name; errors carry the input name instead of a packed C status index |
| csharp | pipe_pressure_drop | The binding exposes scalar results and exceptions; the C function returns a composite record. Use the individual pressure and friction functions as described in csharp/README.md. |
| excel | pipe_pressure_drop | The C result is a record of eight numbers and a regime; a scalar worksheet cell cannot hold that record. Use ONE_PHASE_DP for pressure drop. |
| excel | status_input | C statuses are converted to Excel errors with the input name in the error message; worksheets never receive packed status integers. |
| excel-xll | pipe_pressure_drop | The C result is a record of eight numbers and a regime; a scalar XLOPER12 result cannot hold that record. Use ONE_PHASE_DP for pressure drop. |
| excel-xll | status_input | C statuses are converted to Excel error values; the packed status and its input index are not returned to worksheet cells. |
| go | method_count | the name is `len(Methods())` |
| go | method_name | the name is `Method.Name()` |
| go | status_input | the name is `InvalidInputError.Name`; Go returns a typed error with the input name instead of an encoded C status position. |
| java | pipe_pressure_drop | The scalar Java binding exposes the constituent calculations; its coverage test and README exclude the compound C result record. |
| matlab | pipe_pressure_drop | The MEX value dispatcher returns numeric arrays from scalar C outputs; the compound C result record is excluded by the language guide. Use the constituent calculations. |
| r | pipe_pressure_drop | The vectorized R binding returns numeric vectors from scalar C outputs; the compound C result record is excluded by the README. Use the constituent calculations. |

| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |

Change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in `tools/language_gaps/`: take the version of the base (when the
base does not have the file, `git rm` it), then run the same command. Never join both sides:
this brings back lines of finished functions. A language with no gaps has no file.
