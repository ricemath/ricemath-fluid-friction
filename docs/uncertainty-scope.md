# Uncertainty scope for plain calls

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
| `rust:dispatch::friction_factor` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D:Clamond Re=2040 |
| `rust:dispatch::friction_factor_with` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | D: every method at Re=2040; selected method's seams also apply |
| `rust:dispatch::name` | out: trait, integer or text helper | — | — |
| `rust:duct_laminar::annular_hydraulic_diameter` | in scope | finite 0 <= inner_radius < outer_radius, outer_radius > 0 | none inside the valid formula domain; domain edges below |
| `rust:duct_laminar::annular_laminar_product` | in scope | finite radius_ratio in [0,1) | A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3) |
| `rust:duct_laminar::rectangular_hydraulic_diameter` | in scope | finite width,height > 0; positive representable result | H1 width=height, min/max branch |
| `rust:duct_laminar::rectangular_laminar_product` | in scope | finite aspect_ratio in [0,1] | R1 aspect_ratio=0 endpoint |
| `rust:explicit_1947_1973::alshul_1952` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::churchill_1973` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::eck_1973` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::moody` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1947_1973::wood_1966` | in scope | finite re > 0, ed > 0 (ed=0 gives NoValue) | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::chen_1979` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::churchill_1977` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::jain_1976` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::round_1980` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1976_1980::swamee_jain_1976` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::barr_1981` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::haaland` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::shacham_1980` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1980_1983::zigrang_sylvester_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::manadilli_1997` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::romeo_2002` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::serghides_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_1984_2002::tsal_1989` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | T1 A=0.018; Re or roughness can cross the same surface |
| `rust:explicit_2006_2009::avci_karagoz_2009` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::buzzelli_2008` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::rao_kumar_2007` | in scope | finite re > 0, ed > 0; inverse log denominator nonzero | none inside the valid formula domain; domain edges below |
| `rust:explicit_2006_2009::sonnad_goudar_2006` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_1` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::brkic_2011_2` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::fang_2011` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:explicit_2010_2011::papaevangelo_2010` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:laminar::laminar` | in scope | finite re > 0; representable positive 64/re | none inside the valid formula domain; domain edges below |
| `rust:limits::blasius` | in scope | finite re > 0; representable positive result | none inside the valid formula domain; domain edges below |
| `rust:limits::clamond` | in scope | finite re > 0, ed >= 0; every log argument > 0, real power defined, divisors nonzero, final value finite and > 0 | none inside the valid formula domain; domain edges below |
| `rust:limits::prandtl_von_karman_nikuradse` | in scope | finite re > 0; positive finite Lambert result | L2 Lambert start l=1; adaptive iterations |
| `rust:limits::von_karman` | in scope | finite ed >= 0; ed=0 yields NoValue; ed != 3.7; positive finite result | none inside the valid formula domain; domain edges below |
| `rust:pressure::darcy_weisbach` | in scope | finite fd,l,d,rho > 0, v >= 0; v=0 yields NoValue | none inside the valid formula domain; domain edges below |
| `rust:pressure::one_phase_dp` | in scope | finite m,rho,mu,d,l > 0, roughness >= 0; derived re,ed and pressure must be valid | P1 derived Re=2040; default Clamond branch |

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

## Release notes

This inventory prepares uncertainty support; plain scalar behavior is unchanged.

## Technical notes

Source locators: src/dispatch.rs (Re=2040), src/explicit_1984_2002.rs (Tsal), src/colebrook.rs (ed=3.3 and denominator selection), src/lambert.rs (start and iteration stopping), src/duct_laminar.rs (duct branches), src/pressure.rs (derived flow). Read: direct. Exact equations and decimal constants come from these sources and tools/oracle/formulas.py. Rebuild the report rather than editing numeric cells.
