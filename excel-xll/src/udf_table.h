/* One row per UDF: used by xll.c (registration) and by the test harness. */
#ifndef UDF_TABLE_H
#define UDF_TABLE_H

#include "udf_methods.h"

#define UDF_MAX_ARGS 6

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
};

#define UDF_ROW_COUNT (sizeof udf_rows / sizeof udf_rows[0])

#endif
