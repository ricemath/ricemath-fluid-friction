/*
 * Darcy friction factors and single-phase pipe pressure drop, in f64 and f32.
 * Value functions return status 0 and write *out exactly once on success.
 * Every other status leaves *out untouched; a null out returns 3.
 * Otherwise out must be aligned and writable for one value of its type.
 * Invalid input is 1 + 256 * (k + 1), naming zero-based parameter position k,
 * or 1 when the input name is unknown. rm_friction_status_kind gives the code.
 * Pressure functions use SI: mass flow kg/s, density kg/m^3, viscosity Pa s,
 * lengths m, velocity m/s, and pressure drop Pa. Friction factors are unitless.
 * Calls have no mutable global state and may run at the same time.
 * Returned strings are static, nul-terminated, and must not be freed.
 * Unwinding panics return 4; panic=abort builds terminate on panic.
 */
#ifndef RICEMATH_FLUID_FRICTION_H
#define RICEMATH_FLUID_FRICTION_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define RM_FRICTION_OK 0
#define RM_FRICTION_INVALID_INPUT 1
#define RM_FRICTION_NO_VALUE 2
#define RM_FRICTION_NULL_POINTER 3
#define RM_FRICTION_PANIC 4
#define RM_FRICTION_UNKNOWN_ERROR 5
#define RM_FRICTION_UNKNOWN_METHOD 6

#define RM_FRICTION_METHOD_LAMINAR 0
#define RM_FRICTION_METHOD_COLEBROOK 1
#define RM_FRICTION_METHOD_CLAMOND 2
#define RM_FRICTION_METHOD_BLASIUS 3
#define RM_FRICTION_METHOD_PRANDTL_VON_KARMAN_NIKURADSE 4
#define RM_FRICTION_METHOD_VON_KARMAN 5
#define RM_FRICTION_METHOD_MOODY 6
#define RM_FRICTION_METHOD_ALSHUL_1952 7
#define RM_FRICTION_METHOD_WOOD_1966 8
#define RM_FRICTION_METHOD_CHURCHILL_1973 9
#define RM_FRICTION_METHOD_ECK_1973 10
#define RM_FRICTION_METHOD_JAIN_1976 11
#define RM_FRICTION_METHOD_SWAMEE_JAIN_1976 12
#define RM_FRICTION_METHOD_CHURCHILL_1977 13
#define RM_FRICTION_METHOD_CHEN_1979 14
#define RM_FRICTION_METHOD_ROUND_1980 15
#define RM_FRICTION_METHOD_SHACHAM_1980 16
#define RM_FRICTION_METHOD_BARR_1981 17
#define RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_1 18
#define RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_2 19
#define RM_FRICTION_METHOD_HAALAND 20
#define RM_FRICTION_METHOD_SERGHIDES_1 21
#define RM_FRICTION_METHOD_SERGHIDES_2 22
#define RM_FRICTION_METHOD_TSAL_1989 23
#define RM_FRICTION_METHOD_MANADILLI_1997 24
#define RM_FRICTION_METHOD_ROMEO_2002 25
#define RM_FRICTION_METHOD_SONNAD_GOUDAR_2006 26
#define RM_FRICTION_METHOD_RAO_KUMAR_2007 27
#define RM_FRICTION_METHOD_BUZZELLI_2008 28
#define RM_FRICTION_METHOD_AVCI_KARAGOZ_2009 29
#define RM_FRICTION_METHOD_PAPAEVANGELO_2010 30
#define RM_FRICTION_METHOD_BRKIC_2011_1 31
#define RM_FRICTION_METHOD_BRKIC_2011_2 32
#define RM_FRICTION_METHOD_FANG_2011 33
#define RM_FRICTION_METHOD_COUNT 34
#define RM_FRICTION_LAMINAR_TRANSITION_PIPE 2040.0

/* Functions of Reynolds number re and relative roughness ed. */
int32_t rm_friction_colebrook(double re, double ed, double *out);
int32_t rm_friction_colebrook_f32(float re, float ed, float *out);
int32_t rm_friction_clamond(double re, double ed, double *out);
int32_t rm_friction_clamond_f32(float re, float ed, float *out);
int32_t rm_friction_moody(double re, double ed, double *out);
int32_t rm_friction_moody_f32(float re, float ed, float *out);
int32_t rm_friction_alshul_1952(double re, double ed, double *out);
int32_t rm_friction_alshul_1952_f32(float re, float ed, float *out);
int32_t rm_friction_wood_1966(double re, double ed, double *out);
int32_t rm_friction_wood_1966_f32(float re, float ed, float *out);
int32_t rm_friction_churchill_1973(double re, double ed, double *out);
int32_t rm_friction_churchill_1973_f32(float re, float ed, float *out);
int32_t rm_friction_eck_1973(double re, double ed, double *out);
int32_t rm_friction_eck_1973_f32(float re, float ed, float *out);
int32_t rm_friction_jain_1976(double re, double ed, double *out);
int32_t rm_friction_jain_1976_f32(float re, float ed, float *out);
int32_t rm_friction_swamee_jain_1976(double re, double ed, double *out);
int32_t rm_friction_swamee_jain_1976_f32(float re, float ed, float *out);
int32_t rm_friction_churchill_1977(double re, double ed, double *out);
int32_t rm_friction_churchill_1977_f32(float re, float ed, float *out);
int32_t rm_friction_chen_1979(double re, double ed, double *out);
int32_t rm_friction_chen_1979_f32(float re, float ed, float *out);
int32_t rm_friction_round_1980(double re, double ed, double *out);
int32_t rm_friction_round_1980_f32(float re, float ed, float *out);
int32_t rm_friction_shacham_1980(double re, double ed, double *out);
int32_t rm_friction_shacham_1980_f32(float re, float ed, float *out);
int32_t rm_friction_barr_1981(double re, double ed, double *out);
int32_t rm_friction_barr_1981_f32(float re, float ed, float *out);
int32_t rm_friction_zigrang_sylvester_1(double re, double ed, double *out);
int32_t rm_friction_zigrang_sylvester_1_f32(float re, float ed, float *out);
int32_t rm_friction_zigrang_sylvester_2(double re, double ed, double *out);
int32_t rm_friction_zigrang_sylvester_2_f32(float re, float ed, float *out);
int32_t rm_friction_haaland(double re, double ed, double *out);
int32_t rm_friction_haaland_f32(float re, float ed, float *out);
int32_t rm_friction_serghides_1(double re, double ed, double *out);
int32_t rm_friction_serghides_1_f32(float re, float ed, float *out);
int32_t rm_friction_serghides_2(double re, double ed, double *out);
int32_t rm_friction_serghides_2_f32(float re, float ed, float *out);
int32_t rm_friction_tsal_1989(double re, double ed, double *out);
int32_t rm_friction_tsal_1989_f32(float re, float ed, float *out);
int32_t rm_friction_manadilli_1997(double re, double ed, double *out);
int32_t rm_friction_manadilli_1997_f32(float re, float ed, float *out);
int32_t rm_friction_romeo_2002(double re, double ed, double *out);
int32_t rm_friction_romeo_2002_f32(float re, float ed, float *out);
int32_t rm_friction_sonnad_goudar_2006(double re, double ed, double *out);
int32_t rm_friction_sonnad_goudar_2006_f32(float re, float ed, float *out);
int32_t rm_friction_rao_kumar_2007(double re, double ed, double *out);
int32_t rm_friction_rao_kumar_2007_f32(float re, float ed, float *out);
int32_t rm_friction_buzzelli_2008(double re, double ed, double *out);
int32_t rm_friction_buzzelli_2008_f32(float re, float ed, float *out);
int32_t rm_friction_avci_karagoz_2009(double re, double ed, double *out);
int32_t rm_friction_avci_karagoz_2009_f32(float re, float ed, float *out);
int32_t rm_friction_papaevangelo_2010(double re, double ed, double *out);
int32_t rm_friction_papaevangelo_2010_f32(float re, float ed, float *out);
int32_t rm_friction_brkic_2011_1(double re, double ed, double *out);
int32_t rm_friction_brkic_2011_1_f32(float re, float ed, float *out);
int32_t rm_friction_brkic_2011_2(double re, double ed, double *out);
int32_t rm_friction_brkic_2011_2_f32(float re, float ed, float *out);
int32_t rm_friction_fang_2011(double re, double ed, double *out);
int32_t rm_friction_fang_2011_f32(float re, float ed, float *out);

/* Functions of Reynolds number re. */
int32_t rm_friction_laminar(double re, double *out);
int32_t rm_friction_laminar_f32(float re, float *out);
int32_t rm_friction_blasius(double re, double *out);
int32_t rm_friction_blasius_f32(float re, float *out);
int32_t rm_friction_prandtl_von_karman_nikuradse(double re, double *out);
int32_t rm_friction_prandtl_von_karman_nikuradse_f32(float re, float *out);

/* Function of relative roughness ed. */
int32_t rm_friction_von_karman(double ed, double *out);
int32_t rm_friction_von_karman_f32(float ed, float *out);

/* Dispatcher with default or explicit method selection. */
int32_t rm_friction_friction_factor(double re, double ed, double *out);
int32_t rm_friction_friction_factor_f32(float re, float ed, float *out);
int32_t rm_friction_friction_factor_with(int32_t method, double re, double ed, double *out);
int32_t rm_friction_friction_factor_with_f32(int32_t method, float re, float ed, float *out);

/* Pressure drop. */
int32_t rm_friction_darcy_weisbach(double fd, double l, double d, double rho, double v, double *out);
int32_t rm_friction_darcy_weisbach_f32(float fd, float l, float d, float rho, float v, float *out);
int32_t rm_friction_one_phase_dp(double m, double rho, double mu, double d, double roughness, double l, double *out);
int32_t rm_friction_one_phase_dp_f32(float m, float rho, float mu, float d, float roughness, float l, float *out);

/*
 * Whole pipe in one call (SI: m^3/s, kg/m^3, Pa s, m, m, m, m/s^2). The record holds velocity,
 * Reynolds number, relative roughness, Darcy friction factor, pressure drop (Pa), head loss (m),
 * pressure gradient (Pa/m), pumping power (W) and regime. A null out returns 3. Invalid input
 * names the argument by position (volume_flow is 0). Measured inputs: use the _u functions.
 */
#define RM_FRICTION_REGIME_LAMINAR 0
#define RM_FRICTION_REGIME_TURBULENT 1
typedef struct {
  double velocity, reynolds, relative_roughness, friction_factor, pressure_drop, head_loss,
      pressure_gradient, pumping_power;
  int32_t regime;
} rm_pipe_pressure_drop;
typedef struct {
  float velocity, reynolds, relative_roughness, friction_factor, pressure_drop, head_loss,
      pressure_gradient, pumping_power;
  int32_t regime;
} rm_pipe_pressure_drop_f32;
int32_t rm_friction_pipe_pressure_drop(double volume_flow, double density, double viscosity, double diameter, double roughness, double length, double gravity, rm_pipe_pressure_drop *out);
int32_t rm_friction_pipe_pressure_drop_f32(float volume_flow, float density, float viscosity, float diameter, float roughness, float length, float gravity, rm_pipe_pressure_drop_f32 *out);

/* Laminar flow in ducts: friction factor times Reynolds number, and hydraulic diameter (m). */
int32_t rm_friction_rectangular_laminar_product(double aspect_ratio, double *out);
int32_t rm_friction_rectangular_laminar_product_f32(float aspect_ratio, float *out);
int32_t rm_friction_annular_laminar_product(double radius_ratio, double *out);
int32_t rm_friction_annular_laminar_product_f32(float radius_ratio, float *out);
int32_t rm_friction_rectangular_hydraulic_diameter(double width, double height, double *out);
int32_t rm_friction_rectangular_hydraulic_diameter_f32(float width, float height, float *out);
int32_t rm_friction_annular_hydraulic_diameter(double inner_radius, double outer_radius, double *out);
int32_t rm_friction_annular_hydraulic_diameter_f32(float inner_radius, float outer_radius, float *out);

/* BEGIN GENERATED NUMBER FORMS */
typedef struct { int64_t num; int64_t den; } rm_ratio;
int32_t rm_friction_colebrook_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_colebrook_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_friction_factor_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_friction_factor_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_friction_factor_with_ratio(int32_t method, rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_friction_factor_with_i64(int32_t method, int64_t re, int64_t ed, double *out);
int32_t rm_friction_rectangular_laminar_product_ratio(rm_ratio aspect_ratio, double *out);
int32_t rm_friction_rectangular_laminar_product_i64(int64_t aspect_ratio, double *out);
int32_t rm_friction_annular_laminar_product_ratio(rm_ratio radius_ratio, double *out);
int32_t rm_friction_annular_laminar_product_i64(int64_t radius_ratio, double *out);
int32_t rm_friction_rectangular_hydraulic_diameter_ratio(rm_ratio width, rm_ratio height, double *out);
int32_t rm_friction_rectangular_hydraulic_diameter_i64(int64_t width, int64_t height, double *out);
int32_t rm_friction_annular_hydraulic_diameter_ratio(rm_ratio inner_radius, rm_ratio outer_radius, double *out);
int32_t rm_friction_annular_hydraulic_diameter_i64(int64_t inner_radius, int64_t outer_radius, double *out);
int32_t rm_friction_moody_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_moody_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_alshul_1952_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_alshul_1952_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_wood_1966_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_wood_1966_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_churchill_1973_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_churchill_1973_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_eck_1973_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_eck_1973_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_jain_1976_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_jain_1976_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_swamee_jain_1976_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_swamee_jain_1976_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_churchill_1977_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_churchill_1977_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_chen_1979_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_chen_1979_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_round_1980_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_round_1980_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_shacham_1980_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_shacham_1980_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_barr_1981_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_barr_1981_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_zigrang_sylvester_1_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_zigrang_sylvester_1_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_zigrang_sylvester_2_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_zigrang_sylvester_2_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_haaland_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_haaland_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_serghides_1_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_serghides_1_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_serghides_2_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_serghides_2_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_tsal_1989_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_tsal_1989_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_manadilli_1997_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_manadilli_1997_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_romeo_2002_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_romeo_2002_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_sonnad_goudar_2006_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_sonnad_goudar_2006_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_rao_kumar_2007_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_rao_kumar_2007_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_buzzelli_2008_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_buzzelli_2008_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_avci_karagoz_2009_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_avci_karagoz_2009_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_papaevangelo_2010_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_papaevangelo_2010_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_brkic_2011_1_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_brkic_2011_1_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_brkic_2011_2_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_brkic_2011_2_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_fang_2011_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_fang_2011_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_laminar_ratio(rm_ratio re, double *out);
int32_t rm_friction_laminar_i64(int64_t re, double *out);
int32_t rm_friction_clamond_ratio(rm_ratio re, rm_ratio ed, double *out);
int32_t rm_friction_clamond_i64(int64_t re, int64_t ed, double *out);
int32_t rm_friction_blasius_ratio(rm_ratio re, double *out);
int32_t rm_friction_blasius_i64(int64_t re, double *out);
int32_t rm_friction_prandtl_von_karman_nikuradse_ratio(rm_ratio re, double *out);
int32_t rm_friction_prandtl_von_karman_nikuradse_i64(int64_t re, double *out);
int32_t rm_friction_von_karman_ratio(rm_ratio ed, double *out);
int32_t rm_friction_von_karman_i64(int64_t ed, double *out);
int32_t rm_friction_darcy_weisbach_ratio(rm_ratio fd, rm_ratio l, rm_ratio d, rm_ratio rho, rm_ratio v, double *out);
int32_t rm_friction_darcy_weisbach_i64(int64_t fd, int64_t l, int64_t d, int64_t rho, int64_t v, double *out);
int32_t rm_friction_one_phase_dp_ratio(rm_ratio m, rm_ratio rho, rm_ratio mu, rm_ratio d, rm_ratio roughness, rm_ratio l, double *out);
int32_t rm_friction_one_phase_dp_i64(int64_t m, int64_t rho, int64_t mu, int64_t d, int64_t roughness, int64_t l, double *out);
int32_t rm_friction_pipe_pressure_drop_ratio(rm_ratio volume_flow, rm_ratio density, rm_ratio viscosity, rm_ratio diameter, rm_ratio roughness, rm_ratio length, rm_ratio gravity, rm_pipe_pressure_drop *out);
int32_t rm_friction_pipe_pressure_drop_i64(int64_t volume_flow, int64_t density, int64_t viscosity, int64_t diameter, int64_t roughness, int64_t length, int64_t gravity, rm_pipe_pressure_drop *out);
/* END GENERATED NUMBER FORMS */

/* Status and library information helpers. */
int32_t rm_friction_status_kind(int32_t status);
int32_t rm_friction_status_input(int32_t status);
const char *rm_friction_status_name(int32_t status);
const char *rm_friction_version(void);
int32_t rm_friction_method_count(void);
const char *rm_friction_method_name(int32_t method);
double rm_friction_laminar_transition_pipe(void);

#ifdef __cplusplus
}
#endif

#endif
