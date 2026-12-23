using System.Runtime.InteropServices;

namespace RiceMath.FluidFriction;

/// <summary>The calls of the C library.</summary>
internal static partial class Native
{
    internal const string Lib = "ricemath_fluid_friction_capi";

    [LibraryImport(Lib)]
    internal static partial int rm_friction_colebrook(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_colebrook_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_clamond(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_clamond_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_moody(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_moody_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_alshul_1952(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_alshul_1952_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_wood_1966(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_wood_1966_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_churchill_1973(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_churchill_1973_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_eck_1973(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_eck_1973_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_jain_1976(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_jain_1976_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_swamee_jain_1976(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_swamee_jain_1976_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_churchill_1977(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_churchill_1977_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_chen_1979(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_chen_1979_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_round_1980(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_round_1980_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_shacham_1980(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_shacham_1980_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_barr_1981(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_barr_1981_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_zigrang_sylvester_1(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_zigrang_sylvester_1_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_zigrang_sylvester_2(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_zigrang_sylvester_2_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_haaland(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_haaland_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_serghides_1(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_serghides_1_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_serghides_2(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_serghides_2_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_tsal_1989(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_tsal_1989_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_manadilli_1997(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_manadilli_1997_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_romeo_2002(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_romeo_2002_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_sonnad_goudar_2006(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_sonnad_goudar_2006_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_rao_kumar_2007(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_rao_kumar_2007_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_buzzelli_2008(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_buzzelli_2008_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_avci_karagoz_2009(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_avci_karagoz_2009_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_papaevangelo_2010(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_papaevangelo_2010_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_brkic_2011_1(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_brkic_2011_1_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_brkic_2011_2(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_brkic_2011_2_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_fang_2011(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_fang_2011_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_laminar(double re, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_laminar_f32(float re, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_blasius(double re, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_blasius_f32(float re, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_prandtl_von_karman_nikuradse(double re, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_prandtl_von_karman_nikuradse_f32(float re, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_von_karman(double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_von_karman_f32(float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_friction_factor(double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_friction_factor_f32(float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_friction_factor_with(int method, double re, double ed, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_friction_factor_with_f32(int method, float re, float ed, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_darcy_weisbach(double fd, double l, double d, double rho, double v, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_darcy_weisbach_f32(float fd, float l, float d, float rho, float v, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_one_phase_dp(double m, double rho, double mu, double d, double roughness, double l, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_one_phase_dp_f32(float m, float rho, float mu, float d, float roughness, float l, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_rectangular_laminar_product(double aspect_ratio, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_rectangular_laminar_product_f32(float aspect_ratio, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_annular_laminar_product(double radius_ratio, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_annular_laminar_product_f32(float radius_ratio, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_rectangular_hydraulic_diameter(double width, double height, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_rectangular_hydraulic_diameter_f32(float width, float height, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_annular_hydraulic_diameter(double inner_radius, double outer_radius, out double result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_annular_hydraulic_diameter_f32(float inner_radius, float outer_radius, out float result);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_status_kind(int status);

    [LibraryImport(Lib)]
    internal static partial int rm_friction_status_input(int status);

    [LibraryImport(Lib)]
    internal static partial nint rm_friction_status_name(int status);

    [LibraryImport(Lib)]
    internal static partial nint rm_friction_version();

    [LibraryImport(Lib)]
    internal static partial int rm_friction_method_count();

    [LibraryImport(Lib)]
    internal static partial nint rm_friction_method_name(int method);

    [LibraryImport(Lib)]
    internal static partial double rm_friction_laminar_transition_pipe();
}
