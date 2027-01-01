//! Pointers to every exported C function, so the linker keeps them in the module file.
//! Made by `tools/gen_keep.py` from the C headers. Do not edit by hand.
use core::sync::atomic::AtomicPtr;

/// One pointer for each exported C function.
#[used]
pub(crate) static KEEP: [AtomicPtr<()>; 348] = [
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_alshul_1952 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_alshul_1952_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_alshul_1952_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_alshul_1952_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_alshul_1952_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_alshul_1952_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_alshul_1952_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_alshul_1952_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_annular_hydraulic_diameter as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_hydraulic_diameter_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_annular_hydraulic_diameter_f32_u
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_hydraulic_diameter_i64 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_hydraulic_diameter_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_hydraulic_diameter_propagate_f32
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_hydraulic_diameter_ratio as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_annular_hydraulic_diameter_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_annular_laminar_product as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_laminar_product_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_annular_laminar_product_f32_u
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_laminar_product_i64 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_laminar_product_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_laminar_product_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_annular_laminar_product_ratio as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_annular_laminar_product_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_avci_karagoz_2009 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_avci_karagoz_2009_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_avci_karagoz_2009_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_avci_karagoz_2009_i64 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_avci_karagoz_2009_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_avci_karagoz_2009_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_avci_karagoz_2009_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_avci_karagoz_2009_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_barr_1981 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_barr_1981_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_barr_1981_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_barr_1981_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_barr_1981_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_barr_1981_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_barr_1981_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_barr_1981_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_blasius as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_blasius_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_blasius_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_blasius_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_blasius_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_blasius_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_blasius_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_blasius_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_1 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_1_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_brkic_2011_1_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_1_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_1_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_1_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_1_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_brkic_2011_1_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_2 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_2_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_brkic_2011_2_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_2_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_2_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_2_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_brkic_2011_2_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_brkic_2011_2_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_buzzelli_2008 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_buzzelli_2008_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_buzzelli_2008_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_buzzelli_2008_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_buzzelli_2008_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_buzzelli_2008_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_buzzelli_2008_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_buzzelli_2008_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_chen_1979 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_chen_1979_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_chen_1979_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_chen_1979_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_chen_1979_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_chen_1979_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_chen_1979_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_chen_1979_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1973 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1973_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_churchill_1973_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1973_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1973_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_churchill_1973_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1973_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_churchill_1973_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1977 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1977_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_churchill_1977_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1977_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1977_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_churchill_1977_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_churchill_1977_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_churchill_1977_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_clamond as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_clamond_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_clamond_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_clamond_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_clamond_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_clamond_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_clamond_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_clamond_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_colebrook as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_colebrook_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_colebrook_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_colebrook_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_colebrook_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_colebrook_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_colebrook_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_colebrook_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_darcy_weisbach as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_darcy_weisbach_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_darcy_weisbach_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_darcy_weisbach_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_darcy_weisbach_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_darcy_weisbach_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_darcy_weisbach_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_darcy_weisbach_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_eck_1973 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_eck_1973_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_eck_1973_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_eck_1973_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_eck_1973_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_eck_1973_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_eck_1973_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_eck_1973_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_fang_2011 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_fang_2011_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_fang_2011_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_fang_2011_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_fang_2011_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_fang_2011_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_fang_2011_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_fang_2011_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_friction_factor_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_friction_factor_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_friction_factor_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_with as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_with_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_friction_factor_with_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_with_i64 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_friction_factor_with_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_friction_factor_with_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_friction_factor_with_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_friction_factor_with_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_haaland as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_haaland_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_haaland_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_haaland_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_haaland_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_haaland_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_haaland_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_haaland_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_jain_1976 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_jain_1976_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_jain_1976_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_jain_1976_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_jain_1976_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_jain_1976_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_jain_1976_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_jain_1976_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_laminar as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_laminar_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_laminar_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_laminar_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_laminar_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_laminar_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_laminar_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_laminar_transition_pipe as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_laminar_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_manadilli_1997 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_manadilli_1997_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_manadilli_1997_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_manadilli_1997_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_manadilli_1997_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_manadilli_1997_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_manadilli_1997_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_manadilli_1997_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_method_count as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_method_name as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_moody as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_moody_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_moody_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_moody_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_moody_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_moody_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_moody_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_moody_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_note_text as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_one_phase_dp as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_one_phase_dp_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_one_phase_dp_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_one_phase_dp_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_one_phase_dp_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_one_phase_dp_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_one_phase_dp_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_one_phase_dp_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_papaevangelo_2010 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_papaevangelo_2010_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_papaevangelo_2010_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_papaevangelo_2010_i64 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_papaevangelo_2010_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_papaevangelo_2010_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_papaevangelo_2010_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_papaevangelo_2010_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_pipe_pressure_drop as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_pipe_pressure_drop_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_pipe_pressure_drop_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_pipe_pressure_drop_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_prandtl_von_karman_nikuradse as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_prandtl_von_karman_nikuradse_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_prandtl_von_karman_nikuradse_f32_u
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_prandtl_von_karman_nikuradse_i64 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_prandtl_von_karman_nikuradse_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_prandtl_von_karman_nikuradse_propagate_f32
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_prandtl_von_karman_nikuradse_ratio as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_prandtl_von_karman_nikuradse_u
            as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_rao_kumar_2007 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_rao_kumar_2007_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_rao_kumar_2007_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_rao_kumar_2007_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_rao_kumar_2007_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rao_kumar_2007_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_rao_kumar_2007_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_rao_kumar_2007_u as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_hydraulic_diameter as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_hydraulic_diameter_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_rectangular_hydraulic_diameter_f32_u
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_hydraulic_diameter_i64 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_hydraulic_diameter_propagate
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_hydraulic_diameter_propagate_f32
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_hydraulic_diameter_ratio as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_rectangular_hydraulic_diameter_u
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_laminar_product as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_laminar_product_f32 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_rectangular_laminar_product_f32_u
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_laminar_product_i64 as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_laminar_product_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_laminar_product_propagate_f32
            as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_rectangular_laminar_product_ratio as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_rectangular_laminar_product_u
            as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_romeo_2002 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_romeo_2002_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_romeo_2002_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_romeo_2002_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_romeo_2002_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_romeo_2002_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_romeo_2002_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_romeo_2002_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_round_1980 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_round_1980_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_round_1980_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_round_1980_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_round_1980_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_round_1980_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_round_1980_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_round_1980_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_1 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_1_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_serghides_1_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_1_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_1_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_1_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_1_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_serghides_1_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_2 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_2_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_serghides_2_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_2_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_2_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_2_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_serghides_2_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_serghides_2_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_shacham_1980 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_shacham_1980_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_shacham_1980_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_shacham_1980_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_shacham_1980_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_shacham_1980_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_shacham_1980_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_shacham_1980_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_sonnad_goudar_2006 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_sonnad_goudar_2006_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_sonnad_goudar_2006_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_sonnad_goudar_2006_i64 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_sonnad_goudar_2006_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_sonnad_goudar_2006_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_sonnad_goudar_2006_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_sonnad_goudar_2006_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_status_input as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_status_kind as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_status_name as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_swamee_jain_1976 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_swamee_jain_1976_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_swamee_jain_1976_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_swamee_jain_1976_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_swamee_jain_1976_propagate as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_swamee_jain_1976_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_swamee_jain_1976_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_swamee_jain_1976_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_tsal_1989 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_tsal_1989_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_tsal_1989_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_tsal_1989_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_tsal_1989_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_tsal_1989_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_tsal_1989_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_tsal_1989_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_version as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_von_karman as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_von_karman_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_von_karman_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_von_karman_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_von_karman_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_von_karman_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_von_karman_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_von_karman_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_wood_1966 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_wood_1966_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_wood_1966_f32_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_wood_1966_i64 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_wood_1966_propagate as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_wood_1966_propagate_f32 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_wood_1966_ratio as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::measured::rm_friction_wood_1966_u as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_1 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_1_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_zigrang_sylvester_1_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_1_i64 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_1_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_1_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_1_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_zigrang_sylvester_1_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_2 as *mut ()),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_2_f32 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_zigrang_sylvester_2_f32_u as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_2_i64 as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_2_propagate as *mut (),
    ),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_2_propagate_f32 as *mut (),
    ),
    AtomicPtr::new(ricemath_fluid_friction_capi::rm_friction_zigrang_sylvester_2_ratio as *mut ()),
    AtomicPtr::new(
        ricemath_fluid_friction_capi::measured::rm_friction_zigrang_sylvester_2_u as *mut (),
    ),
];
