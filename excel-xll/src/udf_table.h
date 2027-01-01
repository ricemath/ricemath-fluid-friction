/* One row per UDF: used by xll.c (registration) and by the test harness. */
#ifndef UDF_TABLE_H
#define UDF_TABLE_H

#include "udf_methods.h"

#define UDF_MAX_ARGS 12

struct udf_row {
  const char *proc;
  const char *types;
  const char *id;
  int nargs;
  const char *arg_names;
  const char *help;
  const char *arg_help[UDF_MAX_ARGS];
};

static const struct udf_row udf_rows[] = {
    {"ff_method_name", "QB$", "METHOD_NAME", 1, "method", "Name of a friction method",
     {"Zero-based method index"}},
    {"ff_method_count", "Q$", "METHOD_COUNT", 0, "", "Number of friction methods", {""}},
    {"ff_version", "Q$", "VERSION", 0, "", "Version of the C library", {""}},
    {"ff_friction_factor", "QBB$", "FRICTION_FACTOR", 2, "re,ed",
     "Darcy friction factor (dimensionless)",
     {"Reynolds number (dimensionless)", "Relative roughness (dimensionless)"}},
    {"ff_friction_factor_with", "QBBB$", "FRICTION_FACTOR_WITH", 3, "method,re,ed",
     "Darcy friction factor by method number (dimensionless)",
     {"Method number 0 to 33", "Reynolds number (dimensionless)",
      "Relative roughness (dimensionless)"}},
    {"ff_darcy_weisbach", "QBBBBB$", "DARCY_WEISBACH", 5, "fd,l,d,rho,v",
     "Darcy-Weisbach pressure drop (Pa)",
     {"Friction factor (dimensionless)", "Pipe length (m)", "Pipe diameter (m)",
      "Density (kg/m3)", "Mean velocity (m/s)"}},
    {"ff_one_phase_dp", "QBBBBBB$", "ONE_PHASE_DP", 6, "m,rho,mu,d,roughness,l",
     "Single-phase pressure drop (Pa)",
     {"Mass flow (kg/s)", "Density (kg/m3)", "Dynamic viscosity (Pa s)", "Pipe diameter (m)",
      "Absolute roughness (m)", "Pipe length (m)"}},
/* One row per method of udf_methods.h. */
#define ROW_RE(n, id, help, rh, eh) {"ff_" #n, "QB$", id, 1, "re", help, {rh}},
#define ROW_ED(n, id, help, rh, eh) {"ff_" #n, "QB$", id, 1, "ed", help, {eh}},
#define ROW_BOTH(n, id, help, rh, eh) {"ff_" #n, "QBB$", id, 2, "re,ed", help, {rh, eh}},
#define ROW_X(n, s, id, help, rh, eh) ROW_##s(n, id, help, rh, eh)
    UDF_METHODS(ROW_X)
    /* Laminar flow in ducts. */
    {"ff_rectangular_laminar_product", "QB$", "RECTANGULAR_LAMINAR_PRODUCT", 1, "aspect_ratio",
     "Friction factor times Reynolds number of laminar flow in a rectangular duct (-)",
     {"Aspect ratio, short side over long side (-), from 0 to 1"}},
    {"ff_annular_laminar_product", "QB$", "ANNULAR_LAMINAR_PRODUCT", 1, "radius_ratio",
     "Friction factor times Reynolds number of laminar flow in an annulus (-)",
     {"Radius ratio, inner over outer radius (-), from 0 up to below 1"}},
    {"ff_rectangular_hydraulic_diameter", "QBB$", "RECTANGULAR_HYDRAULIC_DIAMETER", 2,
     "width,height", "Hydraulic diameter of a rectangular duct (m)",
     {"Width (m), positive", "Height (m), positive"}},
    {"ff_annular_hydraulic_diameter", "QBB$", "ANNULAR_HYDRAULIC_DIAMETER", 2,
     "inner_radius,outer_radius", "Hydraulic diameter of an annulus (m)",
     {"Inner radius (m)", "Outer radius (m), larger than the inner radius"}},
    {"ff_laminar_transition_pipe", "Q$", "LAMINAR_TRANSITION_PIPE", 0, "",
     "Reynolds number below which FRICTION_FACTOR uses laminar flow (-)",
     {""}},
/* Measured rows: the inputs, then one standard deviation for each input. The result is one row:
   value, std_dev, note. */
#define SD_RE "Standard deviation of re (-); empty counts as 0"
#define SD_ED "Standard deviation of ed (-); empty counts as 0"
#define ROWU_RE(n, id, help, rh, eh) \
  {"ff_" #n "_u", "QBB$", id "_U", 2, "re,re_sd", help ", with std_dev: value, std_dev, note", {rh, SD_RE}},
#define ROWU_ED(n, id, help, rh, eh) \
  {"ff_" #n "_u", "QBB$", id "_U", 2, "ed,ed_sd", help ", with std_dev: value, std_dev, note", {eh, SD_ED}},
#define ROWU_BOTH(n, id, help, rh, eh) \
  {"ff_" #n "_u", "QBBBB$", id "_U", 4, "re,ed,re_sd,ed_sd", help ", with std_dev: value, std_dev, note", {rh, eh, SD_RE, SD_ED}},
#define ROWU_X(n, s, id, help, rh, eh) ROWU_##s(n, id, help, rh, eh)
    UDF_METHODS(ROWU_X)
    {"ff_friction_factor_u", "QBBBB$", "FRICTION_FACTOR_U", 4, "re,ed,re_sd,ed_sd",
     "Darcy friction factor, with std_dev: value, std_dev, note",
     {"Reynolds number (dimensionless)", "Relative roughness (dimensionless)", SD_RE, SD_ED}},
    {"ff_friction_factor_with_u", "QBBBBB$", "FRICTION_FACTOR_WITH_U", 5,
     "method,re,ed,re_sd,ed_sd", "Darcy friction factor by method number, with std_dev: value, std_dev, note",
     {"Method number 0 to 33", "Reynolds number (dimensionless)",
      "Relative roughness (dimensionless)", SD_RE, SD_ED}},
    {"ff_darcy_weisbach_u", "QBBBBBBBBBB$", "DARCY_WEISBACH_U", 10,
     "fd,l,d,rho,v,fd_sd,l_sd,d_sd,rho_sd,v_sd",
     "Darcy-Weisbach pressure drop (Pa), with std_dev: value, std_dev, note",
     {"Friction factor (dimensionless)", "Pipe length (m)", "Pipe diameter (m)",
      "Density (kg/m3)", "Mean velocity (m/s)", "Standard deviation of fd; empty counts as 0",
      "Standard deviation of l (m); empty counts as 0",
      "Standard deviation of d (m); empty counts as 0",
      "Standard deviation of rho (kg/m3); empty counts as 0",
      "Standard deviation of v (m/s); empty counts as 0"}},
    {"ff_one_phase_dp_u", "QBBBBBBBBBBBB$", "ONE_PHASE_DP_U", 12,
     "m,rho,mu,d,roughness,l,m_sd,rho_sd,mu_sd,d_sd,roughness_sd,l_sd",
     "Single-phase pressure drop (Pa), with std_dev: value, std_dev, note",
     {"Mass flow (kg/s)", "Density (kg/m3)", "Dynamic viscosity (Pa s)", "Pipe diameter (m)",
      "Absolute roughness (m)", "Pipe length (m)",
      "Standard deviation of m (kg/s); empty counts as 0",
      "Standard deviation of rho (kg/m3); empty counts as 0",
      "Standard deviation of mu (Pa s); empty counts as 0",
      "Standard deviation of d (m); empty counts as 0",
      "Standard deviation of roughness (m); empty counts as 0",
      "Standard deviation of l (m); empty counts as 0"}},
    {"ff_rectangular_hydraulic_diameter_u", "QBBBB$", "RECTANGULAR_HYDRAULIC_DIAMETER_U", 4,
     "width,height,width_sd,height_sd",
     "Hydraulic diameter of a rectangular duct (m), with std_dev: value, std_dev, note",
     {"Width (m), positive", "Height (m), positive",
      "Standard deviation of width (m); empty counts as 0",
      "Standard deviation of height (m); empty counts as 0"}},
    {"ff_annular_hydraulic_diameter_u", "QBBBB$", "ANNULAR_HYDRAULIC_DIAMETER_U", 4,
     "inner_radius,outer_radius,inner_radius_sd,outer_radius_sd",
     "Hydraulic diameter of an annulus (m), with std_dev: value, std_dev, note",
     {"Inner radius (m)", "Outer radius (m), larger than the inner radius",
      "Standard deviation of inner_radius (m); empty counts as 0",
      "Standard deviation of outer_radius (m); empty counts as 0"}},
    {"ff_rectangular_laminar_product_u", "QBB$", "RECTANGULAR_LAMINAR_PRODUCT_U", 2,
     "aspect_ratio,aspect_ratio_sd",
     "Laminar product f*Re of a rectangular duct, with std_dev: value, std_dev, note",
     {"Aspect ratio, in [0, 1]", "Standard deviation of aspect_ratio; empty counts as 0"}},
    {"ff_annular_laminar_product_u", "QBB$", "ANNULAR_LAMINAR_PRODUCT_U", 2,
     "radius_ratio,radius_ratio_sd",
     "Laminar product f*Re of an annulus, with std_dev: value, std_dev, note",
     {"Radius ratio, in [0, 1)", "Standard deviation of radius_ratio; empty counts as 0"}},
};

#define UDF_ROW_COUNT (sizeof udf_rows / sizeof udf_rows[0])

#endif
