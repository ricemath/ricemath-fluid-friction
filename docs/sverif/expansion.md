# Expansion after release 0.1

This is a proposed scope, not an amendment to PLAN.md or an implementation task.
Inputs read: PLAN.md (scope, exclusions, F1–F10), PROVENANCE.md,
docs/sverif/dod.md, spec/*.yaml examples for pressure and Clamond, and src/lib.rs
public re-exports. The latter already expose pressure, dispatch and the listed
correlations, but none of the proposed scalar interfaces below.

No fluids clone is present. Network access is forbidden for this session, so the
pinned upstream revision was not fetched. Upstream function names below come
from PLAN.md and existing specs; no claim is made to have read upstream text.
The names/docstrings of fittings.py, core.py and geometry.py were not read:
PROVENANCE.md does not authorize them, and this row cannot edit that file.
An owner-approved provenance row is required before that research. No papers,
tables, GPL/LGPL code, Numerical Recipes or Boost source were read.

## Reading the table

Every sketch is `pub fn name<T: Float>(...) -> Result<T, Error>` unless stated
otherwise. SI units apply: q in m³/s, d/roughness/l/head in m, nu in m²/s,
mu in Pa·s, rho in kg/m³, dp in Pa, g in m/s²; fd is Darcy and ff is Fanning.
All numeric interfaces support f32 and f64, no allocation, no_std and libm only.
Crate ownership is a proposal: “here” means ricemath-fluid-friction; other catalog
crate names are descriptive shelf labels, not assertions that a crate exists.

Source codes: R means the repository formulas in spec/one_phase_dp.yaml and
spec/darcy_weisbach.yaml (MIT OR Apache-2.0), derived via fluids friction.py at
commit 7737f7051109d4de62cfccfc38af37a9214c3103 (MIT). F means that pinned
friction.py as named by PLAN.md, not read in this session. T means a textbook
topic without a selected/read source; formula/data licensing research is still
required. MIT code permission does not establish permission for embedded data.

O means an independent 60-digit mpmath formula; X means pinned fluids in float64,
with explicit independent input/output transformations for new wrappers; P means
Colebrook-based physics where applicable, plus algebraic properties. Future
generators must set k and measured P bands per PLAN.md:F7–F9; no hand fixtures.
An unavailable X equivalent is a blocker to starting that candidate, not a pass.

Size is in medium rows: core/spec/oracle/fixtures 1–2 unless stated otherwise.
Each candidate also needs five separate binding rows (C, wasm, Go, ctypes, pyo3)
to meet the binding done bar; Go's row includes cgo. Add a sixth integration/docs
row for root exports, examples, gate/report changes and binding parity checks.
Thus “1+5+1” means seven rows, not one cheap scalar edit. Larger research or data
work is separate. Excel and other consumers require an explicit scope decision.
Future packets must authorize oracle/fixture and integration file sets separately
from function rows; this document does not relax AGENTS.md file ownership.

## Candidates

| ID | Kind; owner | Name and signature sketch | User reason and source | Source/licence | Oracle route | Size (core+bindings+integration) | Needs and exclusion assessment |
|---|---|---|---|---|---|---|---|
| C1 | Convenience; here | `friction_factor_from_flow(q: T, d: T, roughness: T, nu: T)` | Avoid repeated Re/ed conversions for measured volumetric flow; frequent use, R velocity/Re formulas. | R | O formula; X transformed friction_factor; P Colebrook | 1+5+1 | No new crate/tool/lint; define zero flow and intermediate overflow. Draft available. |
| C2 | Convenience; here | `pressure_drop_from_flow(q: T, rho: T, mu: T, d: T, roughness: T, l: T)` | Calculate pipe pressure drop directly from volumetric flow; frequent use, R one_phase_dp. | R | O formula; X one_phase_dP with m=rho*q; P Colebrook pressure | 1+5+1 | No new crate/tool/lint; avoid requiring representable mass flow. Draft available. |
| C3 | Convenience; here | `head_loss(fd: T, l: T, d: T, v: T, g: T)` | Supply pump head in metres without density cancellation by callers; textbook Darcy-Weisbach topic, R pressure formula. | R; head conversion proposed here | O formula; X transformed one_phase_dP; P Colebrook head | 1+5+1 | No new crate/tool/lint; caller supplies gravity, no geographic default. Draft available. |
| C4 | Convenience; here | `fanning_factor(re: T, ed: T)` | Prevent factor-of-four mistakes in Fanning-based calculations; textbook friction convention, R Darcy dispatcher. | R; conversion proposed here | O Darcy/4; X friction_factor/4; P Colebrook/4 | 1+5+1 | No new crate/tool/lint; name units/convention on every binding. Draft available. |
| C5 | Convenience; here | `transmission_factor(fd: T)` | Convert Darcy output for transmission-factor users; F transmission_factor. | F/MIT; equation still to verify | O conversion; X transmission_factor; P algebra/Colebrook input | 1+5+1 | No new crate/tool/lint expected; PLAN's one-line-conversion exclusion still holds for 0.1, weak standalone priority. |
| C6 | Convenience; here | `reynolds_from_factor(fd: T, ed: T)` | Infer turbulent Re from a measured factor; textbook inverse Colebrook topic. | R for Darcy convention; T for inverse derivation | O inverse; X independent bracketed fluids Colebrook; P forward Colebrook residual | 2+5+1 | Research attainable-factor domain, conditioning and smooth/rough limits; no solver dependency authorized. |
| C7 | Convenience; here | `diameter_from_pressure(dp: T, q: T, rho: T, mu: T, roughness: T, l: T)` | Size a pipe for a pressure budget; frequent pipe-sizing use, R. | R | O independent root; X bracketed one_phase_dP; P Colebrook pressure residual | 2+5+1 | Research brackets, uniqueness and 2040 switch discontinuity; no general solver crate authorized. |
| S1 | Sibling; here after data clearance | `ft_crane(d: T)` | Match fully turbulent pipe factors used with Crane fitting coefficients; F ft_Crane. | F/MIT code; Farshad material-data terms unresolved | O verified formula/data; X ft_Crane; P Colebrook with verified effective inputs | 2+5+1 plus data review | PLAN excluded dependence on roughness_Farshad material data; still blocked on data rights and exact model. |
| S2 | Sibling; here | `friction_factor_methods(re: T, ed: T) -> Result<MethodSet, Error>` | Show correlation choices within published ranges; F range filter. | F/MIT; verify range table provenance | O independent range predicates; X friction_factor_methods; P boundary/set properties | 2+5+1 | Define allocation-free MethodSet and stable IDs; PLAN deferred this filter without further rationale, still optional metadata. No new crate/lint expected. |
| S3 | Sibling; here | `clamond_fast(re: T, ed: T)` | Offer a measured speed/accuracy tradeoff; F Clamond fast option. | F/MIT; existing spec/clamond.yaml cites Clamond via fluids | O verified truncated algorithm; X Clamond(fast=True); P measured Colebrook band | 2+5+1 | PLAN excluded fast mode without a detailed reason; defer until benchmarks prove useful savings and an accuracy contract. No new crate expected. |
| S4 | Sibling; here only if justified | `colebrook_with_tolerance(re: T, ed: T, tol: T)` | Bound iterative residual for callers who request it; F Colebrook tol options. | F/MIT; existing Colebrook spec | O implicit equation; X Colebrook(tol=...); P independent residual | 2+5+1 | PLAN omitted numerical/mpmath options; exact existing solver reduces need. Research stopping rule; Python mpmath mode cannot become a runtime dependency. |
| A1 | Adjacent; curved-pipe catalog crate | `curved_friction(re: T, ed: T, d: T, coil_d: T)` | Account for curvature losses in coils; PLAN Later curved pipes/helical coils. | T; F curved-pipe inventory unverified, data terms unknown | O selected correlation; X upstream equivalent to identify; P straight-pipe limit only where justified | 2+5+1 per selected correlation plus research | Select correlation and curvature/transition range, inspect allowed sources first; new crate needs owner approval, lint policy inherited. |
| A2 | Adjacent; geometry catalog crate | `hydraulic_diameter(area: T, wetted_perimeter: T)` | Convert non-round duct geometry before turbulent friction estimates; PLAN Later non-round ducts, textbook hydraulic diameter. | T; core.py/geometry.py names/docstrings not read | O 4A/P; X equivalent to identify; P circle identity, not universal Colebrook agreement | 1+5+1 plus source review | Decide geometry owner and source admission; warn laminar shape factors differ. No new tool/lint expected. |
| A3 | Adjacent; roughness-data catalog crate | `material_roughness(material: Material, d: T)` | Replace manual material lookup for relative roughness; PLAN Later roughness tables. | F/MIT code; _roughness, HHR_roughness, Farshad data terms need owner check | O independent transcription/formula; X selected lookup; P bounds/unit checks | 2+5+1 plus licensing/catalog rows | Data rights, material names, edition, uncertainty and interpolation are blockers; no data copied here. New crate needs approval. |
| A4 | Adjacent; fittings catalog crate | `fitting_pressure_drop(k: T, rho: T, v: T)` plus later selected K lookup | Add valve/bend losses to pipe losses; frequent pipe-system use, planned fittings shelf. | T for dp=K*rho*v²/2; fittings.py inventory unreviewed; K data terms unresolved | O equation; X upstream equivalent to identify; P additivity/unit checks | 1+5+1 for equation; 2+5+1 per K family plus rights review | Own in fittings, not here; approve names/docstrings provenance before selection. No K table assumed licensed by MIT. |

## Draft contracts and start conditions

Four drafts in proposed/ use the existing spec keys with `status: proposed`.
They are not active specs and create no exports or fixtures. All citations name
only repository text actually read; they do not inherit another author's
`read: direct` claim for fluids. Formula conventions for head and Fanning are
explicit proposed design choices, pending source confirmation before execution.

For these four drafts, invalid/nonfinite inputs produce InvalidInput naming the
original parameter. Nonfinite results or positive results rounded to zero produce
NoValue. Intermediate overflow alone must not reject a representable result;
the implementation packet must choose a stable evaluation order. Draft ranges
are computational domains, not asserted empirical validity. Zero length returns
zero after all input validation; zero flow remains outside these first drafts.

Future tests must exercise both types, invalid input order, signed zero, NaN,
infinities, subnormal/extreme values, and the 2040 dispatch boundary. O/X fixture
budgets and P bands must be generated independently, not guessed here. A wrapper
calling itself or another wrapper under test is never its own validation route.
Implementation acceptance includes D3/D4 errors and physics, D5 binding parity,
D6 units/citations/examples, and D7 fixture integrity from docs/sverif/dod.md.

Document review criteria (no new executable code): given this document, when the
table is counted, then 15 candidates each have all eight requested fields;
given proposed/, when drafts are inspected, then four named YAML specs have
the existing key layout, proposed status and O/X/P plans; given the final tree,
when the project gate runs, then it exits zero with final line GATE GREEN.
The launcher's mandatory worker record is the sole path exception outside
docs/sverif/; it contains an activity account, not settings or task-plan state.

## Ranked list (best first)

1. C1 friction_factor_from_flow — [draft](proposed/friction_factor_from_flow.yaml); decide overflow strategy and approve generator/integration rows.
2. C2 pressure_drop_from_flow — [draft](proposed/pressure_drop_from_flow.yaml); decide stable direct evaluation versus mass-flow composition.
3. C3 head_loss — [draft](proposed/head_loss.yaml); confirm the head convention/source and mandatory caller gravity.
4. C4 fanning_factor — [draft](proposed/fanning_factor.yaml); confirm convention/source and separate naming across bindings.
5. C5 transmission_factor — verify pinned equation and whether reciprocal conversion also merits a distinct function.
6. A2 hydraulic_diameter — approve geometry ownership, provenance and non-round applicability documentation.
7. A4 fitting_pressure_drop — confirm fittings ownership and separate scalar equation from K-data research.
8. S2 friction_factor_methods — choose allocation-free representation and verify range inclusivity against pinned table.
9. C6 reynolds_from_factor — choose turbulent-only domain and accuracy near the rough limit.
10. C7 diameter_from_pressure — choose brackets and behavior where dispatch creates ambiguous targets.
11. S3 clamond_fast — require a benchmark gain and generated error bound before adding another mode.
12. A1 curved_friction — choose one correlation, owning crate and licensed source before drafting formulas.
13. S1 ft_crane — clear Farshad data rights and verify exact effective-roughness construction.
14. A3 material_roughness — clear each dataset's rights, edition and uncertainty policy.
15. S4 colebrook_with_tolerance — establish user demand beyond the existing exact interface and a precise residual contract.
