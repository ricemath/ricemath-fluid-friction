# Open verification findings after the last fixes

Evaluated 2027-01-01 at base `34da17d5472d4f0a08d417009e0b108161ea6f9b`.
The evaluated checkout retains repair commit
`81062c247a6774fb4e8ba0994e6a4689a4466e33`; the older authorized base alone
was not the source tested in this recheck.
Current grade: **B**, the lowest open grade. The authoritative evidence and
statement table are the final recheck section of `report.md`.
These are remaining findings, not code repairs made by this verification task.

## F2 — B: incomplete Clamond specification (D2.13)

`spec/clamond.yaml:11` uses f_1, while line 12 only describes it as the iterate
after the first correction of f_0. The first-correction equation is absent.
The other three historical notation defects are corrected. The passing
`specification_contracts` test checks citation locators and cannot close this
mathematical notation gap. A follow-up must complete that equation from the
permitted formula source and independently check the complete expression.
No unread paper locator is needed or authorized.

## F4 — B: verification coverage still incomplete

- **D1.43, upstream inventory:** stored pinned-X samples replay successfully,
  but isolated Python cannot import fluids and no pinned source was supplied
  for a new inventory comparison. The historical 70-name inventory is not
  independently reread evidence from this run. Repeat against the permitted
  clean pinned source when it is available; do not substitute another revision.
- **D3.12, paired precision stress:** the laminar f32-overflow/f64-finite witness
  passes, along with the existing extreme matrix. Explicit fresh paired
  Churchill-power and Serghides-cancellation witnesses remain unproved.
- **D4.2, falling segments:** the 31 derivation entries pass, but the existing
  test does not assert a fresh ordered-pair inventory for every unary and
  dispatcher API. Complete that inventory using independent O values and
  combined allowances, without assuming universal monotonicity.
- **D4.5, roughness trend:** fresh grid O values agree, but the test does not
  explicitly check the ordering of viscous contributions as ed increases.
  Check that clause directly using the independent Colebrook equation terms.
- **D5.7, D5.8, D5.12, D5.13, blanket binding claims:** scalar/duct replay passes
  through C, wasm, Go, cgo, ctypes and a freshly built pyo3 wheel. Fresh C/wasm
  uncertainty records also pass. This does not establish every fresh uncertainty
  error/method/precision combination across all bindings. Python gradient
  records and uncertain laminar duct products, and Go float32 uncertainty
  records, are outside the support stated in `release-scope.md`. They remain
  explicit B limits wherever the frozen broader criterion requires them; no
  unsupported interface is counted as tested. Any scope decision belongs to
  the owner, not this recheck.
- **D7.4, tolerance audit:** common replay equations and current SVERIF assertions
  were read, independent representative k/bands regenerate exactly and fixture
  hashes match. The exhaustive assertion-to-contract audit is still missing.
- **D7.6, unstated empirical ranges:** generator/replay code uses the stated
  default range and conditions P on in_range. The current derivation replay
  does not establish separate fresh inside/outside tag checks for every
  unstated-range spec. Complete those checks without presenting the default
  validation range as a published empirical range.

These limits retain B. They do not establish a current numerical C-grade failure.
No forbidden source was read, requested as a workaround or used to close a finding.
The source availability limit concerns permitted fluids, not a paid standard.

## Factory validation pending (D7.9)

The execution rules prohibit the full gate in this session. The factory must run
`tools/gate.sh` on the resulting head and require exit 0 and final line
`GATE GREEN`. Focused passing commands and historical green gates do not close
that criterion on this base.

F1, F3, F5, F6, F7, F8, F9 and the original F10 wording finding are closed with
fresh evidence in `report.md`. No follow-up is requested for their original
regressions. Broad cross-binding coverage remains F4 as listed above.
