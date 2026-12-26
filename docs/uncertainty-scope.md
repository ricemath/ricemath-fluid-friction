# Uncertainty scope for plain calls

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Existing calls keep their signatures and result bits. This table identifies where a later uncertainty API can use local slopes.

Generated with `python3 tools/oracle/gen_uncertainty_scope.py`, mpmath 1.3.0 at 50 decimal digits. Inputs and branches were read directly from the repository sources; no external paper was read.

All numeric scalar functions are in scope, including exact arithmetic on real inputs. Integer, text, batch and trait helpers are out of scope. C scalar wrappers share the corresponding Rust limits and seams; status and metadata functions are helpers.

| public function | decision | input limits | seams |
| --- | --- | --- | --- |
| `c:rm_friction_alshul_1952` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_alshul_1952_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_annular_hydraulic_diameter` | in scope | finite 0 <= inner_radius < outer_radius, outer_radius > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_annular_hydraulic_diameter_f32` | in scope | finite 0 <= inner_radius < outer_radius, outer_radius > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_annular_laminar_product` | in scope | finite radius_ratio in [0,1) | A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3) |
| `c:rm_friction_annular_laminar_product_f32` | in scope | finite radius_ratio in [0,1) | A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3) |
| `c:rm_friction_avci_karagoz_2009` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_avci_karagoz_2009_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_barr_1981` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_barr_1981_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_blasius` | in scope | finite re > 0; representable positive result | none inside the valid formula domain; domain edges below |
| `c:rm_friction_blasius_f32` | in scope | finite re > 0; representable positive result | none inside the valid formula domain; domain edges below |
| `c:rm_friction_brkic_2011_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_brkic_2011_1_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_brkic_2011_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_brkic_2011_2_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_buzzelli_2008` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_buzzelli_2008_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_chen_1979` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_chen_1979_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_churchill_1973` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_churchill_1973_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_churchill_1977` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_churchill_1977_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_clamond` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_clamond_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_colebrook` | in scope | finite re > 0, 0 <= ed < 3.7; ed*re must not overflow | C1 ed=3.3; C2 a=W/2; L1 Lambert start l=1; adaptive iterations |
| `c:rm_friction_colebrook_f32` | in scope | finite re > 0, 0 <= ed < 3.7; ed*re must not overflow | C1 ed=3.3; C2 a=W/2; L1 Lambert start l=1; adaptive iterations |
| `c:rm_friction_darcy_weisbach` | in scope | finite fd,l,d,rho > 0, v >= 0; v=0 yields NoValue | none inside the valid formula domain; domain edges below |
| `c:rm_friction_darcy_weisbach_f32` | in scope | finite fd,l,d,rho > 0, v >= 0; v=0 yields NoValue | none inside the valid formula domain; domain edges below |
| `c:rm_friction_eck_1973` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_eck_1973_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_fang_2011` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_fang_2011_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_friction_factor` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D:Clamond Re=2040 |
| `c:rm_friction_friction_factor_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D:Clamond Re=2040 |
| `c:rm_friction_friction_factor_with` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D: every method at Re=2040; selected method's seams also apply |
| `c:rm_friction_friction_factor_with_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D: every method at Re=2040; selected method's seams also apply |
| `c:rm_friction_haaland` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_haaland_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_jain_1976` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_jain_1976_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_laminar` | in scope | finite re > 0; representable positive 64/re | none inside the valid formula domain; domain edges below |
| `c:rm_friction_laminar_f32` | in scope | finite re > 0; representable positive 64/re | none inside the valid formula domain; domain edges below |
| `c:rm_friction_laminar_transition_pipe` | out: trait, integer or text helper | — | — |
| `c:rm_friction_manadilli_1997` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_manadilli_1997_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_method_count` | out: trait, integer or text helper | — | — |
| `c:rm_friction_method_name` | out: trait, integer or text helper | — | — |
| `c:rm_friction_moody` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_moody_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_one_phase_dp` | in scope | finite m,rho,mu,d,l > 0, roughness >= 0; derived re,ed and pressure must be valid | P1 derived Re=2040; default Clamond branch |
| `c:rm_friction_one_phase_dp_f32` | in scope | finite m,rho,mu,d,l > 0, roughness >= 0; derived re,ed and pressure must be valid | P1 derived Re=2040; default Clamond branch |
| `c:rm_friction_papaevangelo_2010` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_papaevangelo_2010_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_prandtl_von_karman_nikuradse` | in scope | finite re > 0; positive finite Lambert result | L2 Lambert start l=1; adaptive iterations |
| `c:rm_friction_prandtl_von_karman_nikuradse_f32` | in scope | finite re > 0; positive finite Lambert result | L2 Lambert start l=1; adaptive iterations |
| `c:rm_friction_rao_kumar_2007` | in scope | finite re > 0, ed > 0; inverse log denominator nonzero | none inside the valid formula domain; domain edges below |
| `c:rm_friction_rao_kumar_2007_f32` | in scope | finite re > 0, ed > 0; inverse log denominator nonzero | none inside the valid formula domain; domain edges below |
| `c:rm_friction_rectangular_hydraulic_diameter` | in scope | finite width,height > 0; positive representable result | H1 width=height, min/max branch |
| `c:rm_friction_rectangular_hydraulic_diameter_f32` | in scope | finite width,height > 0; positive representable result | H1 width=height, min/max branch |
| `c:rm_friction_rectangular_laminar_product` | in scope | finite aspect_ratio in [0,1] | R1 aspect_ratio=0 endpoint |
| `c:rm_friction_rectangular_laminar_product_f32` | in scope | finite aspect_ratio in [0,1] | R1 aspect_ratio=0 endpoint |
| `c:rm_friction_romeo_2002` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_romeo_2002_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_round_1980` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_round_1980_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_serghides_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_serghides_1_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_serghides_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_serghides_2_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_shacham_1980` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_shacham_1980_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_sonnad_goudar_2006` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_sonnad_goudar_2006_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_status_input` | out: trait, integer or text helper | — | — |
| `c:rm_friction_status_kind` | out: trait, integer or text helper | — | — |
| `c:rm_friction_status_name` | out: trait, integer or text helper | — | — |
| `c:rm_friction_swamee_jain_1976` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_swamee_jain_1976_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_tsal_1989` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | T1 A=0.018; Re or roughness can cross the same surface |
| `c:rm_friction_tsal_1989_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | T1 A=0.018; Re or roughness can cross the same surface |
| `c:rm_friction_version` | out: trait, integer or text helper | — | — |
| `c:rm_friction_von_karman` | in scope | finite ed >= 0; ed=0 yields NoValue; ed != 3.7; positive finite result | none inside the valid formula domain; domain edges below |
| `c:rm_friction_von_karman_f32` | in scope | finite ed >= 0; ed=0 yields NoValue; ed != 3.7; positive finite result | none inside the valid formula domain; domain edges below |
| `c:rm_friction_wood_1966` | in scope | finite re > 0, ed > 0 (ed=0 gives NoValue) | none inside the valid formula domain; domain edges below |
| `c:rm_friction_wood_1966_f32` | in scope | finite re > 0, ed > 0 (ed=0 gives NoValue) | none inside the valid formula domain; domain edges below |
| `c:rm_friction_zigrang_sylvester_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_zigrang_sylvester_1_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_zigrang_sylvester_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `c:rm_friction_zigrang_sylvester_2_f32` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:Float::abs` | out: trait, integer or text helper | — | — |
| `rust:Float::cbrt` | out: trait, integer or text helper | — | — |
| `rust:Float::exp` | out: trait, integer or text helper | — | — |
| `rust:Float::from_f64` | out: trait, integer or text helper | — | — |
| `rust:Float::is_finite` | out: trait, integer or text helper | — | — |
| `rust:Float::is_nan` | out: trait, integer or text helper | — | — |
| `rust:Float::ln` | out: trait, integer or text helper | — | — |
| `rust:Float::ln_1p` | out: trait, integer or text helper | — | — |
| `rust:Float::log10` | out: trait, integer or text helper | — | — |
| `rust:Float::narrow` | out: trait, integer or text helper | — | — |
| `rust:Float::powf` | out: trait, integer or text helper | — | — |
| `rust:Float::sqrt` | out: trait, integer or text helper | — | — |
| `rust:Float::to_f64` | out: trait, integer or text helper | — | — |
| `rust:batch::batch_kernel` | out: batch/array or kernel helper | — | — |
| `rust:batch::darcy_weisbach_batch` | out: batch/array or kernel helper | — | — |
| `rust:batch::friction_factor_batch` | out: batch/array or kernel helper | — | — |
| `rust:batch::friction_factor_with_batch` | out: batch/array or kernel helper | — | — |
| `rust:colebrook::colebrook` | in scope | finite re > 0, 0 <= ed < 3.7; ed*re must not overflow | C1 ed=3.3; C2 a=W/2; L1 Lambert start l=1; adaptive iterations |
| `rust:colebrook::colebrook_propagate` | out: uncertainty form of colebrook, not a plain input | finite re > 0, 0 <= ed < 3.7; ed*re must not overflow | C1 ed=3.3; C2 a=W/2; L1 Lambert start l=1; adaptive iterations |
| `rust:colebrook::colebrook_u` | out: uncertainty form of colebrook, not a plain input | finite re > 0, 0 <= ed < 3.7; ed*re must not overflow | C1 ed=3.3; C2 a=W/2; L1 Lambert start l=1; adaptive iterations |
| `rust:dispatch::friction_factor` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D:Clamond Re=2040 |
| `rust:dispatch::friction_factor_propagate` | out: uncertainty form of friction_factor, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D:Clamond Re=2040 |
| `rust:dispatch::friction_factor_u` | out: uncertainty form of friction_factor, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D:Clamond Re=2040 |
| `rust:dispatch::friction_factor_with` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D: every method at Re=2040; selected method's seams also apply |
| `rust:dispatch::friction_factor_with_propagate` | out: uncertainty form of friction_factor_with, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D: every method at Re=2040; selected method's seams also apply |
| `rust:dispatch::friction_factor_with_u` | out: uncertainty form of friction_factor_with, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D: every method at Re=2040; selected method's seams also apply |
| `rust:dispatch::name` | out: trait, integer or text helper | — | — |
| `rust:duct_laminar::annular_hydraulic_diameter` | in scope | finite 0 <= inner_radius < outer_radius, outer_radius > 0 | none inside the valid formula domain; domain edges below |
| `rust:duct_laminar::annular_hydraulic_diameter_propagate` | out: uncertainty form of annular_hydraulic_diameter, not a plain input | finite 0 <= inner_radius < outer_radius, outer_radius > 0 | none inside the valid formula domain; domain edges below |
| `rust:duct_laminar::annular_hydraulic_diameter_u` | out: uncertainty form of annular_hydraulic_diameter, not a plain input | finite 0 <= inner_radius < outer_radius, outer_radius > 0 | none inside the valid formula domain; domain edges below |
| `rust:duct_laminar::annular_laminar_product` | in scope | finite radius_ratio in [0,1) | A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3) |
| `rust:duct_laminar::annular_laminar_product_propagate` | out: uncertainty form of annular_laminar_product, not a plain input | finite radius_ratio in [0,1) | A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3) |
| `rust:duct_laminar::annular_laminar_product_u` | out: uncertainty form of annular_laminar_product, not a plain input | finite radius_ratio in [0,1) | A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3) |
| `rust:duct_laminar::rectangular_hydraulic_diameter` | in scope | finite width,height > 0; positive representable result | H1 width=height, min/max branch |
| `rust:duct_laminar::rectangular_hydraulic_diameter_propagate` | out: uncertainty form of rectangular_hydraulic_diameter, not a plain input | finite width,height > 0; positive representable result | H1 width=height, min/max branch |
| `rust:duct_laminar::rectangular_hydraulic_diameter_u` | out: uncertainty form of rectangular_hydraulic_diameter, not a plain input | finite width,height > 0; positive representable result | H1 width=height, min/max branch |
| `rust:duct_laminar::rectangular_laminar_product` | in scope | finite aspect_ratio in [0,1] | R1 aspect_ratio=0 endpoint |
| `rust:duct_laminar::rectangular_laminar_product_propagate` | out: uncertainty form of rectangular_laminar_product, not a plain input | finite aspect_ratio in [0,1] | R1 aspect_ratio=0 endpoint |
| `rust:duct_laminar::rectangular_laminar_product_u` | out: uncertainty form of rectangular_laminar_product, not a plain input | finite aspect_ratio in [0,1] | R1 aspect_ratio=0 endpoint |
| `rust:explicit_1947_1973::alshul_1952` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::alshul_1952_propagate` | out: uncertainty form of alshul_1952, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::alshul_1952_u` | out: uncertainty form of alshul_1952, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::churchill_1973` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::churchill_1973_propagate` | out: uncertainty form of churchill_1973, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::churchill_1973_u` | out: uncertainty form of churchill_1973, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::eck_1973` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::eck_1973_propagate` | out: uncertainty form of eck_1973, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::eck_1973_u` | out: uncertainty form of eck_1973, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::moody` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::moody_propagate` | out: uncertainty form of moody, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::moody_u` | out: uncertainty form of moody, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::wood_1966` | in scope | finite re > 0, ed > 0 (ed=0 gives NoValue) | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::wood_1966_propagate` | out: uncertainty form of wood_1966, not a plain input | finite re > 0, ed > 0 (ed=0 gives NoValue) | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::wood_1966_u` | out: uncertainty form of wood_1966, not a plain input | finite re > 0, ed > 0 (ed=0 gives NoValue) | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::chen_1979` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::chen_1979_propagate` | out: uncertainty form of chen_1979, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::chen_1979_u` | out: uncertainty form of chen_1979, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::churchill_1977` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::churchill_1977_propagate` | out: uncertainty form of churchill_1977, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::churchill_1977_u` | out: uncertainty form of churchill_1977, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::jain_1976` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::jain_1976_propagate` | out: uncertainty form of jain_1976, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::jain_1976_u` | out: uncertainty form of jain_1976, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::round_1980` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::round_1980_propagate` | out: uncertainty form of round_1980, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::round_1980_u` | out: uncertainty form of round_1980, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::swamee_jain_1976` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::swamee_jain_1976_propagate` | out: uncertainty form of swamee_jain_1976, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::swamee_jain_1976_u` | out: uncertainty form of swamee_jain_1976, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::barr_1981` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::barr_1981_propagate` | out: uncertainty form of barr_1981, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::barr_1981_u` | out: uncertainty form of barr_1981, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::haaland` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::haaland_propagate` | out: uncertainty form of haaland, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::haaland_u` | out: uncertainty form of haaland, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::shacham_1980` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::shacham_1980_propagate` | out: uncertainty form of shacham_1980, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::shacham_1980_u` | out: uncertainty form of shacham_1980, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_1_propagate` | out: uncertainty form of zigrang_sylvester_1, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_1_u` | out: uncertainty form of zigrang_sylvester_1, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_2_propagate` | out: uncertainty form of zigrang_sylvester_2, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_2_u` | out: uncertainty form of zigrang_sylvester_2, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::manadilli_1997` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::manadilli_1997_propagate` | out: uncertainty form of manadilli_1997, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::manadilli_1997_u` | out: uncertainty form of manadilli_1997, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::romeo_2002` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::romeo_2002_propagate` | out: uncertainty form of romeo_2002, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::romeo_2002_u` | out: uncertainty form of romeo_2002, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_1_propagate` | out: uncertainty form of serghides_1, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_1_u` | out: uncertainty form of serghides_1, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_2_propagate` | out: uncertainty form of serghides_2, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_2_u` | out: uncertainty form of serghides_2, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::tsal_1989` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | T1 A=0.018; Re or roughness can cross the same surface |
| `rust:explicit_1984_2002::tsal_1989_propagate` | out: uncertainty form of tsal_1989, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | T1 A=0.018; Re or roughness can cross the same surface |
| `rust:explicit_1984_2002::tsal_1989_u` | out: uncertainty form of tsal_1989, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | T1 A=0.018; Re or roughness can cross the same surface |
| `rust:explicit_2006_2009::avci_karagoz_2009` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::avci_karagoz_2009_propagate` | out: uncertainty form of avci_karagoz_2009, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::avci_karagoz_2009_u` | out: uncertainty form of avci_karagoz_2009, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::buzzelli_2008` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::buzzelli_2008_propagate` | out: uncertainty form of buzzelli_2008, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::buzzelli_2008_u` | out: uncertainty form of buzzelli_2008, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::rao_kumar_2007` | in scope | finite re > 0, ed > 0; inverse log denominator nonzero | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::rao_kumar_2007_propagate` | out: uncertainty form of rao_kumar_2007, not a plain input | finite re > 0, ed > 0; inverse log denominator nonzero | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::rao_kumar_2007_u` | out: uncertainty form of rao_kumar_2007, not a plain input | finite re > 0, ed > 0; inverse log denominator nonzero | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::sonnad_goudar_2006` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::sonnad_goudar_2006_propagate` | out: uncertainty form of sonnad_goudar_2006, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::sonnad_goudar_2006_u` | out: uncertainty form of sonnad_goudar_2006, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_1_propagate` | out: uncertainty form of brkic_2011_1, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_1_u` | out: uncertainty form of brkic_2011_1, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_2_propagate` | out: uncertainty form of brkic_2011_2, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_2_u` | out: uncertainty form of brkic_2011_2, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::fang_2011` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::fang_2011_propagate` | out: uncertainty form of fang_2011, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::fang_2011_u` | out: uncertainty form of fang_2011, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::papaevangelo_2010` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::papaevangelo_2010_propagate` | out: uncertainty form of papaevangelo_2010, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::papaevangelo_2010_u` | out: uncertainty form of papaevangelo_2010, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:laminar::laminar` | in scope | finite re > 0; representable positive 64/re | none inside the valid formula domain; domain edges below |
| `rust:limits::blasius` | in scope | finite re > 0; representable positive result | none inside the valid formula domain; domain edges below |
| `rust:limits::clamond` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:limits::clamond_propagate` | out: uncertainty form of clamond, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:limits::clamond_u` | out: uncertainty form of clamond, not a plain input | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:limits::prandtl_von_karman_nikuradse` | in scope | finite re > 0; positive finite Lambert result | L2 Lambert start l=1; adaptive iterations |
| `rust:limits::von_karman` | in scope | finite ed >= 0; ed=0 yields NoValue; ed != 3.7; positive finite result | none inside the valid formula domain; domain edges below |
| `rust:pressure::darcy_weisbach` | in scope | finite fd,l,d,rho > 0, v >= 0; v=0 yields NoValue | none inside the valid formula domain; domain edges below |
| `rust:pressure::darcy_weisbach_propagate` | out: uncertainty form of darcy_weisbach, not a plain input | finite fd,l,d,rho > 0, v >= 0; v=0 yields NoValue | none inside the valid formula domain; domain edges below |
| `rust:pressure::darcy_weisbach_u` | out: uncertainty form of darcy_weisbach, not a plain input | finite fd,l,d,rho > 0, v >= 0; v=0 yields NoValue | none inside the valid formula domain; domain edges below |
| `rust:pressure::one_phase_dp` | in scope | finite m,rho,mu,d,l > 0, roughness >= 0; derived re,ed and pressure must be valid | P1 derived Re=2040; default Clamond branch |
| `rust:pressure::one_phase_dp_propagate` | out: uncertainty form of one_phase_dp, not a plain input | finite m,rho,mu,d,l > 0, roughness >= 0; derived re,ed and pressure must be valid | P1 derived Re=2040; default Clamond branch |
| `rust:pressure::one_phase_dp_u` | out: uncertainty form of one_phase_dp, not a plain input | finite m,rho,mu,d,l > 0, roughness >= 0; derived re,ed and pressure must be valid | P1 derived Re=2040; default Clamond branch |
| `rust:whole_task::pipe_pressure_drop` | not in scope for the C forms: the result is a record; each part has its own form for uncertain numbers | finite volume_flow,density,viscosity,diameter,length,gravity > 0, 0 <= roughness < diameter | P1 derived Re=2040; default Clamond branch |
| `rust:whole_task::pipe_pressure_drop_u` | not in scope for the C forms: the result is a record; each part has its own form for uncertain numbers | finite volume_flow,density,viscosity,diameter,length,gravity > 0, 0 <= roughness < diameter | P1 derived Re=2040; default Clamond branch |

## How to read seams

A step is right value minus left value. Slopes are partial derivatives with respect to the coordinate shown, holding the other inputs fixed. The table uses exact decimal formula constants and real arithmetic; it does not predict individual f32/f64 rounding steps. Algorithm-only switches use their common converged equation. Adaptive iteration stopping adds rounding-scale steps rather than a new physical regime.

For illustration, the expected output std_dev is set to 1% of the larger branch value, printed per row. A step at most 1% of that std_dev is labelled corner by this policy, including smooth algorithm switches. A larger step is labelled jump. This is a stated example, not a promise about a caller's measurements; a different std_dev can change the label.

| seam (source branch) | coordinate at seam | value step | left slope | right slope | typical output std_dev | result | coordinate / fixed inputs |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| D:laminar | 2040.0 | 0.0 | -1.5378700499808e-5 | -1.5378700499808e-5 | 0.00031372549019608 | corner | Re; ed=0.0001 |
| D:colebrook | 2040.0 | 0.017840126351808 | -1.5378700499808e-5 | -7.7630479504725e-6 | 0.00049212675371415 | jump | Re; ed=0.0001 |
| D:clamond | 2040.0 | 0.017840126351808 | -1.5378700499808e-5 | -7.7630479504725e-6 | 0.00049212675371415 | jump | Re; ed=0.0001 |
| D:blasius | 2040.0 | 0.015706635646213 | -1.5378700499808e-5 | -5.7695079247329e-6 | 0.00047079184665821 | jump | Re; ed=0.0001 |
| D:prandtl_von_karman_nikuradse | 2040.0 | 0.01776291404078 | -1.5378700499808e-5 | -7.77741430919e-6 | 0.00049135463060388 | jump | Re; ed=0.0001 |
| D:von_karman | 2040.0 | -0.019392751936353 | -1.5378700499808e-5 | 0.0 | 0.00031372549019608 | jump | Re; ed=0.0001 |
| D:moody | 2040.0 | 0.017552675500234 | -1.5378700499808e-5 | -7.0667924085161e-6 | 0.00048925224519842 | jump | Re; ed=0.0001 |
| D:alshul_1952 | 2040.0 | 0.015664233273688 | -1.5378700499808e-5 | -5.7470703445174e-6 | 0.00047036782293296 | jump | Re; ed=0.0001 |
| D:wood_1966 | 2040.0 | 0.041309974994009 | -1.5378700499808e-5 | -1.4052615893463e-5 | 0.00072682524013617 | jump | Re; ed=0.0001 |
| D:churchill_1973 | 2040.0 | 0.019530536871805 | -1.5378700499808e-5 | -8.7626962035483e-6 | 0.00050903085891413 | jump | Re; ed=0.0001 |
| D:eck_1973 | 2040.0 | 0.023630300779513 | -1.5378700499808e-5 | -1.0944727311675e-5 | 0.00055002849799121 | jump | Re; ed=0.0001 |
| D:jain_1976 | 2040.0 | 0.019382770883505 | -1.5378700499808e-5 | -8.7244401335406e-6 | 0.00050755319903113 | jump | Re; ed=0.0001 |
| D:swamee_jain_1976 | 2040.0 | 0.019453848654347 | -1.5378700499808e-5 | -8.7427509272896e-6 | 0.00050826397673954 | jump | Re; ed=0.0001 |
| D:churchill_1977 | 2040.0 | 8.5887598172389e-5 | -1.5378700499808e-5 | -1.3930220621508e-5 | 0.0003145843661778 | jump | Re; ed=0.0001 |
| D:chen_1979 | 2040.0 | 0.017516130649555 | -1.5378700499808e-5 | -7.5422884109421e-6 | 0.00048888679669162 | jump | Re; ed=0.0001 |
| D:round_1980 | 2040.0 | 0.01821303684601 | -1.5378700499808e-5 | -8.4266243277254e-6 | 0.00049585585865618 | jump | Re; ed=0.0001 |
| D:shacham_1980 | 2040.0 | 0.016932659524913 | -1.5378700499808e-5 | -7.1818541508407e-6 | 0.00048305208544521 | jump | Re; ed=0.0001 |
| D:barr_1981 | 2040.0 | 0.017485663789469 | -1.5378700499808e-5 | -7.5520824328648e-6 | 0.00048858212809077 | jump | Re; ed=0.0001 |
| D:zigrang_sylvester_1 | 2040.0 | 0.017334557936237 | -1.5378700499808e-5 | -7.3127764837958e-6 | 0.00048707106955845 | jump | Re; ed=0.0001 |
| D:zigrang_sylvester_2 | 2040.0 | 0.017937718015845 | -1.5378700499808e-5 | -7.8583469824633e-6 | 0.00049310267035453 | jump | Re; ed=0.0001 |
| D:haaland | 2040.0 | 0.019229677633622 | -1.5378700499808e-5 | -8.7020457458932e-6 | 0.0005060222665323 | jump | Re; ed=0.0001 |
| D:serghides_1 | 2040.0 | 0.017839931944301 | -1.5378700499808e-5 | -7.7624321193653e-6 | 0.00049212480963908 | jump | Re; ed=0.0001 |
| D:serghides_2 | 2040.0 | 0.017834822493073 | -1.5378700499808e-5 | -7.7473531522318e-6 | 0.00049207371512681 | jump | Re; ed=0.0001 |
| D:tsal_1989 | 2040.0 | 0.015664233273688 | -1.5378700499808e-5 | -5.7470703445174e-6 | 0.00047036782293296 | jump | Re; ed=0.0001 |
| D:manadilli_1997 | 2040.0 | 0.017849701264709 | -1.5378700499808e-5 | -7.7514676204392e-6 | 0.00049222250284317 | jump | Re; ed=0.0001 |
| D:romeo_2002 | 2040.0 | 0.017905946359576 | -1.5378700499808e-5 | -7.7616690846205e-6 | 0.00049278495379184 | jump | Re; ed=0.0001 |
| D:sonnad_goudar_2006 | 2040.0 | 0.018416093693631 | -1.5378700499808e-5 | -7.9254968999955e-6 | 0.00049788642713239 | jump | Re; ed=0.0001 |
| D:rao_kumar_2007 | 2040.0 | -0.019391384412139 | -1.5378700499808e-5 | -1.7548139250317e-9 | 0.00031372549019608 | jump | Re; ed=0.0001 |
| D:buzzelli_2008 | 2040.0 | 0.01784250270807 | -1.5378700499808e-5 | -7.7651417268443e-6 | 0.00049215051727678 | jump | Re; ed=0.0001 |
| D:avci_karagoz_2009 | 2040.0 | 0.017571311426506 | -1.5378700499808e-5 | -7.5411648345547e-6 | 0.00048943860446114 | jump | Re; ed=0.0001 |
| D:papaevangelo_2010 | 2040.0 | 0.018147345730677 | -1.5378700499808e-5 | -8.0306478861541e-6 | 0.00049519894750285 | jump | Re; ed=0.0001 |
| D:brkic_2011_1 | 2040.0 | 0.016115554895774 | -1.5378700499808e-5 | -7.4205797825785e-6 | 0.00047488103915382 | jump | Re; ed=0.0001 |
| D:brkic_2011_2 | 2040.0 | 0.018195839393188 | -1.5378700499808e-5 | -7.8558748665786e-6 | 0.00049568388412796 | jump | Re; ed=0.0001 |
| D:fang_2011 | 2040.0 | 0.017854676413151 | -1.5378700499808e-5 | -7.7091700537475e-6 | 0.00049227225432758 | jump | Re; ed=0.0001 |
| T1 tsal_1989 | 0.00064900020490404 | -0.0001 | 5.3347265089163 | 6.2761488340192 | 0.000181 | jump | ed; Re=1000000 |
| C1 colebrook | 3.3 | 0.0 | 536.42807947571 | 536.42807947571 | 1.0126560937005 | corner | ed; Re=100000 |
| C2 colebrook | 0.00064252676146417 | 0.0 | 3.8409221466799 | 3.8409221466799 | 0.00020891443528337 | corner | ed; Re=100000; a=W/2 |
| L1 colebrook | 5.9258493489188 | 0.0 | -0.22370958392539 | -0.22370958392539 | 0.013256692922511 | corner | Re; ed=0.0001 |
| L2 smooth-pipe | 5.9262846877554 | 0.0 | -0.22366028590531 | -0.22366028590531 | 0.013254745276196 | corner | Re; ed=0.0 |
| A2 annular_laminar_product | 0.33333333333333 | 5.2579762664055e-25 | 9.3265063557906 | 9.3265063557906 | 0.94183915589497 | corner | radius_ratio |
| H1 rectangular_hydraulic_diameter | 1.0 | 0.0 | 0.5 | 0.5 | 0.01 | corner | width (m); height=1 m |
| P1 one_phase_dp | 0.16022122533308 | 0.037121734912841 | 0.40743665431525 | 1.072583455224 | 0.0010240173491284 | jump | m (kg/s); rho=1000, mu=0.001, d=0.1, roughness=0.00001, l=1 |

## Domain endpoints and numerical limits

All inputs must be finite. Invalid inputs return errors; there is no numeric value or slope on the rejected side. Thus an error boundary has no two-sided numeric step and receives no corner/jump label. Every positive-result function also rejects zero, negative, infinite or NaN results. Overflow and underflow boundaries depend on f32/f64 and intermediate operation order; uncertainty support must propagate these errors, rather than use a derivative across them.

R1: rectangular_laminar_product at aspect_ratio=0 has value 96 and right slope computed below; the left side is outside the domain. Its finite sum approaches that same value, so the endpoint step is zero. At aspect_ratio=1 only the left derivative exists. A1: annular_laminar_product at radius_ratio=0 has value 64 and infinite positive right slope; the left side is invalid. At radius_ratio=1 the limiting value is 96, but the endpoint is rejected. No clamp or material lookup table is present in these scalar modules.

| endpoint | value | allowed-side slope |
| --- | ---: | ---: |
| rectangle a=0 | 96 | -131.49610787675 |
| rectangle a=1 | 56.908307539125 | -1.8738584036752e-17 |
| annulus k=0 | 64 | +infinity |
| annulus k approaches 1 | 96 (limit only) | 0 (limit) |

The formula domain also excludes logarithm arguments at or below zero, zero divisors and non-real fractional powers. These are singular/error surfaces, not hidden regime seams. Turbulent correlation applicability bands in the existing API documentation are advisory and do not select a branch. laminar and blasius have no internal seams; churchill_1977 blends its terms continuously without a regime switch. one_phase_dp inherits the default dispatcher seam, and friction_factor_with additionally inherits the chosen formula's seams. The ed=0 boundary is one-sided even for methods that accept it; no negative roughness is evaluated.

## Plain call reference

### rectangular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

### annular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

### rectangular_hydraulic_diameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

### annular_hydraulic_diameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

### name

**In plain words:** Tells you the short text name of a method, for example for a menu or a report. You call it as `Method::name`.

### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

### alshul_1952_propagate

**In plain words:** Tells you the same result as [alshul_1952_u](#alshul_1952_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### alshul_1952_u

**In plain words:** Tells you the same result as [alshul_1952](#alshul_1952), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### barr_1981_propagate

**In plain words:** Tells you the same result as [barr_1981_u](#barr_1981_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### barr_1981_u

**In plain words:** Tells you the same result as [barr_1981](#barr_1981), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### buzzelli_2008_propagate

**In plain words:** Tells you the same result as [buzzelli_2008_u](#buzzelli_2008_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### buzzelli_2008_u

**In plain words:** Tells you the same result as [buzzelli_2008](#buzzelli_2008), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### chen_1979_propagate

**In plain words:** Tells you the same result as [chen_1979_u](#chen_1979_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### chen_1979_u

**In plain words:** Tells you the same result as [chen_1979](#chen_1979), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### churchill_1973_propagate

**In plain words:** Tells you the same result as [churchill_1973_u](#churchill_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### churchill_1973_u

**In plain words:** Tells you the same result as [churchill_1973](#churchill_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### churchill_1977_propagate

**In plain words:** Tells you the same result as [churchill_1977_u](#churchill_1977_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### churchill_1977_u

**In plain words:** Tells you the same result as [churchill_1977](#churchill_1977), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### colebrook_propagate

**In plain words:** Tells you the same result as [colebrook_u](#colebrook_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### colebrook_u

**In plain words:** Tells you the same result as [colebrook](#colebrook), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### eck_1973_propagate

**In plain words:** Tells you the same result as [eck_1973_u](#eck_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### eck_1973_u

**In plain words:** Tells you the same result as [eck_1973](#eck_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### haaland_propagate

**In plain words:** Tells you the same result as [haaland_u](#haaland_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### haaland_u

**In plain words:** Tells you the same result as [haaland](#haaland), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### jain_1976_propagate

**In plain words:** Tells you the same result as [jain_1976_u](#jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### jain_1976_u

**In plain words:** Tells you the same result as [jain_1976](#jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### manadilli_1997_propagate

**In plain words:** Tells you the same result as [manadilli_1997_u](#manadilli_1997_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### manadilli_1997_u

**In plain words:** Tells you the same result as [manadilli_1997](#manadilli_1997), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### moody_propagate

**In plain words:** Tells you the same result as [moody_u](#moody_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### moody_u

**In plain words:** Tells you the same result as [moody](#moody), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### rao_kumar_2007_propagate

**In plain words:** Tells you the same result as [rao_kumar_2007_u](#rao_kumar_2007_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### rao_kumar_2007_u

**In plain words:** Tells you the same result as [rao_kumar_2007](#rao_kumar_2007), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### romeo_2002_propagate

**In plain words:** Tells you the same result as [romeo_2002_u](#romeo_2002_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### romeo_2002_u

**In plain words:** Tells you the same result as [romeo_2002](#romeo_2002), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### round_1980_propagate

**In plain words:** Tells you the same result as [round_1980_u](#round_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### round_1980_u

**In plain words:** Tells you the same result as [round_1980](#round_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### serghides_1_propagate

**In plain words:** Tells you the same result as [serghides_1_u](#serghides_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### serghides_1_u

**In plain words:** Tells you the same result as [serghides_1](#serghides_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### serghides_2_propagate

**In plain words:** Tells you the same result as [serghides_2_u](#serghides_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### serghides_2_u

**In plain words:** Tells you the same result as [serghides_2](#serghides_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### shacham_1980_propagate

**In plain words:** Tells you the same result as [shacham_1980_u](#shacham_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### shacham_1980_u

**In plain words:** Tells you the same result as [shacham_1980](#shacham_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### sonnad_goudar_2006_propagate

**In plain words:** Tells you the same result as [sonnad_goudar_2006_u](#sonnad_goudar_2006_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### sonnad_goudar_2006_u

**In plain words:** Tells you the same result as [sonnad_goudar_2006](#sonnad_goudar_2006), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### swamee_jain_1976_propagate

**In plain words:** Tells you the same result as [swamee_jain_1976_u](#swamee_jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### swamee_jain_1976_u

**In plain words:** Tells you the same result as [swamee_jain_1976](#swamee_jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### tsal_1989_propagate

**In plain words:** Tells you the same result as [tsal_1989_u](#tsal_1989_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### tsal_1989_u

**In plain words:** Tells you the same result as [tsal_1989](#tsal_1989), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### wood_1966_propagate

**In plain words:** Tells you the same result as [wood_1966_u](#wood_1966_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### wood_1966_u

**In plain words:** Tells you the same result as [wood_1966](#wood_1966), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### zigrang_sylvester_1_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_1_u](#zigrang_sylvester_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### zigrang_sylvester_1_u

**In plain words:** Tells you the same result as [zigrang_sylvester_1](#zigrang_sylvester_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### zigrang_sylvester_2_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_2_u](#zigrang_sylvester_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### zigrang_sylvester_2_u

**In plain words:** Tells you the same result as [zigrang_sylvester_2](#zigrang_sylvester_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### avci_karagoz_2009_propagate

**In plain words:** Tells you the same result as [avci_karagoz_2009_u](#avci_karagoz_2009_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### avci_karagoz_2009_u

**In plain words:** Tells you the same result as [avci_karagoz_2009](#avci_karagoz_2009), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### blasius_propagate

**In plain words:** Tells you the same result as [blasius_u](#blasius_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### blasius_u

**In plain words:** Tells you the same result as [blasius](#blasius), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### brkic_2011_1_propagate

**In plain words:** Tells you the same result as [brkic_2011_1_u](#brkic_2011_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### brkic_2011_1_u

**In plain words:** Tells you the same result as [brkic_2011_1](#brkic_2011_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### brkic_2011_2_propagate

**In plain words:** Tells you the same result as [brkic_2011_2_u](#brkic_2011_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### brkic_2011_2_u

**In plain words:** Tells you the same result as [brkic_2011_2](#brkic_2011_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### clamond_propagate

**In plain words:** Tells you the same result as [clamond_u](#clamond_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### clamond_u

**In plain words:** Tells you the same result as [clamond](#clamond), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### darcy_weisbach_propagate

**In plain words:** Tells you the same result as [darcy_weisbach_u](#darcy_weisbach_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### darcy_weisbach_u

**In plain words:** Tells you the same result as [darcy_weisbach](#darcy_weisbach), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### fang_2011_propagate

**In plain words:** Tells you the same result as [fang_2011_u](#fang_2011_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### fang_2011_u

**In plain words:** Tells you the same result as [fang_2011](#fang_2011), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### friction_factor_propagate

**In plain words:** Tells you the same result as [friction_factor_u](#friction_factor_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### friction_factor_u

**In plain words:** Tells you the same result as [friction_factor](#friction_factor), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### friction_factor_with_propagate

**In plain words:** Tells you the same result as [friction_factor_with_u](#friction_factor_with_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### friction_factor_with_u

**In plain words:** Tells you the same result as [friction_factor_with](#friction_factor_with), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### laminar_propagate

**In plain words:** Tells you the same result as [laminar_u](#laminar_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### laminar_u

**In plain words:** Tells you the same result as [laminar](#laminar), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### one_phase_dp_propagate

**In plain words:** Tells you the same result as [one_phase_dp_u](#one_phase_dp_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### one_phase_dp_u

**In plain words:** Tells you the same result as [one_phase_dp](#one_phase_dp), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### papaevangelo_2010_propagate

**In plain words:** Tells you the same result as [papaevangelo_2010_u](#papaevangelo_2010_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### papaevangelo_2010_u

**In plain words:** Tells you the same result as [papaevangelo_2010](#papaevangelo_2010), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### prandtl_von_karman_nikuradse_propagate

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse_u](#prandtl_von_karman_nikuradse_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### prandtl_von_karman_nikuradse_u

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

### von_karman_propagate

**In plain words:** Tells you the same result as [von_karman_u](#von_karman_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

### von_karman_u

**In plain words:** Tells you the same result as [von_karman](#von_karman), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

## Release notes

This inventory prepares uncertainty support; plain scalar behavior is unchanged.

## Technical notes

Source locators: src/dispatch.rs (Re=2040), src/explicit_1984_2002.rs (Tsal), src/colebrook.rs (ed=3.3 and denominator selection), src/lambert.rs (start and iteration stopping), src/duct_laminar.rs (duct branches), src/pressure.rs (derived flow). Read: direct. Exact equations and decimal constants come from these sources and tools/oracle/formulas.py. Rebuild the report rather than editing numeric cells.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** same method as `von_karman`
