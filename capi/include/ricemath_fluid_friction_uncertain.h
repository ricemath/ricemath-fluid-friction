/*
 * Optional uncertainty interface of the C library: a _propagate function for each plain function
 * that has a Rust _propagate form. Include this header for the types and calls; it includes the
 * plain header unchanged.
 *
 * Arrays: x and std_dev hold the inputs in the order of the plain function. correlation is NULL
 * (independent inputs) or an N by N row-major matrix. The one output goes to out_value[0],
 * out_std_dev[0] and out_note[0]. out_grad is NULL or N partial derivatives, also for exact
 * inputs. error_detail is NULL or receives a static text that names std_dev, correlation or the
 * invalid input. Output memory is written only when the status is 0.
 *
 * Status numbers 0 to 6 are as in the plain header. New: 7 bad std_dev (input encoded as
 * 7 + 256 * (k + 1)), 8 bad correlation matrix, 9 the output is unavailable.
 * Note: 0 is nothing to report; else kind + 256 * (input position + 1), kind 1 near_limit,
 * kind 2 unavailable (value and std_dev are NaN); kind alone is a seam with no named input.
 * A call with a note returns status 0. rm_friction_note_text(note) gives a static text.
 */
#ifndef RICEMATH_FLUID_FRICTION_UNCERTAIN_H
#define RICEMATH_FLUID_FRICTION_UNCERTAIN_H

#include <stdint.h>
#include "ricemath_fluid_friction.h"

#ifdef __cplusplus
extern "C" {
#endif

#define RM_FRICTION_BAD_STD_DEV 7
#define RM_FRICTION_BAD_CORRELATION 8
#define RM_FRICTION_UNAVAILABLE 9
#define RM_FRICTION_NOTE_NEAR_LIMIT 1
#define RM_FRICTION_NOTE_UNAVAILABLE 2

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

const char *rm_friction_note_text(int32_t note);

int32_t rm_friction_colebrook_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_colebrook_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_clamond_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_clamond_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_moody_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_moody_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_alshul_1952_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_alshul_1952_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_wood_1966_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_wood_1966_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_churchill_1973_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_churchill_1973_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_eck_1973_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_eck_1973_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_jain_1976_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_jain_1976_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_swamee_jain_1976_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_swamee_jain_1976_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_churchill_1977_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_churchill_1977_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_chen_1979_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_chen_1979_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_round_1980_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_round_1980_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_shacham_1980_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_shacham_1980_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_barr_1981_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_barr_1981_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_zigrang_sylvester_1_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_zigrang_sylvester_1_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_zigrang_sylvester_2_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_zigrang_sylvester_2_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_haaland_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_haaland_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_serghides_1_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_serghides_1_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_serghides_2_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_serghides_2_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_tsal_1989_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_tsal_1989_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_manadilli_1997_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_manadilli_1997_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_romeo_2002_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_romeo_2002_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_sonnad_goudar_2006_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_sonnad_goudar_2006_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_rao_kumar_2007_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_rao_kumar_2007_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_buzzelli_2008_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_buzzelli_2008_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_avci_karagoz_2009_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_avci_karagoz_2009_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_papaevangelo_2010_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_papaevangelo_2010_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_brkic_2011_1_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_brkic_2011_1_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_brkic_2011_2_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_brkic_2011_2_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_fang_2011_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_fang_2011_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_friction_factor_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_friction_factor_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_laminar_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_laminar_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_blasius_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_blasius_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_prandtl_von_karman_nikuradse_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_prandtl_von_karman_nikuradse_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_von_karman_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_von_karman_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_darcy_weisbach_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_darcy_weisbach_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_one_phase_dp_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_one_phase_dp_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_rectangular_hydraulic_diameter_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_rectangular_hydraulic_diameter_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_annular_hydraulic_diameter_propagate(const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_annular_hydraulic_diameter_propagate_f32(const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);
int32_t rm_friction_friction_factor_with_propagate(int32_t method, const double *x, const double *std_dev, const double *correlation, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, const char **error_detail);
int32_t rm_friction_friction_factor_with_propagate_f32(int32_t method, const float *x, const float *std_dev, const float *correlation, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, const char **error_detail);

#ifdef __cplusplus
}
#endif

#endif
