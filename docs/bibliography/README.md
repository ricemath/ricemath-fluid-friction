# Bibliography register

Every public function shows its sources and its method. The statement must be true, so a gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year` (not needed for code), and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`, `note`. `checked` says where the data were checked and the date, or `"no"`. A Crossref check proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs`, `note`, and `of` for same-as.
- `refs`: a list of `{work, locator, read, via, role}`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `locator` is a page or equation that someone read, or the word `missing`. `role` is formula, algorithm, constants, range or see-also.
- `kind`: published, textbook, derived (this repository derives it), definition (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`, `_into`, `_propagate` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps the code does, the valid range and errors, and the derivation or the source. The heading is the anchor in `method`.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt`: the names at the start; it only gets shorter.

## Complete

A function is complete when it is definition or derived with its section; or another kind with one ref that has a real locator (not `missing`) and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.

## Tool

`python3 -I tools/bibliography.py --check` fails, with the name and what to write, when a public function has no entry and is not in the gap list; a complete function is in the gap list; an incomplete entry is not in the gap list; a gap name is not in `first-gaps.txt`; a name does not exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a spec citation with `work: <key>` says more `read` than the register; or a written file differs from what `--write` gives.

`--write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, a Sources line for each function in `docs/pages/functions.md` and one line in `README.md`.

A spec citation of a publication carries `work: <key>`.
