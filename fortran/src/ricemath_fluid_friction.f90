module ricemath_fluid_friction
  ! Fortran binding of the ricemath fluid friction C library.
  ! A value function returns a status; 0 is success. On any other status the result
  ! argument is left as it was and the program goes on.
  use, intrinsic :: iso_c_binding
  use ricemath_fluid_friction_c
  implicit none
  private
  public :: c_double, c_float, c_int32_t
  public :: pipe_output, pipe_pressure_drop
  public :: RM_FRICTION_OK, &
    & RM_FRICTION_INVALID_INPUT, &
    & RM_FRICTION_NO_VALUE, &
    & RM_FRICTION_NULL_POINTER, &
    & RM_FRICTION_PANIC, &
    & RM_FRICTION_UNKNOWN_ERROR, &
    & RM_FRICTION_UNKNOWN_METHOD, &
    & RM_FRICTION_METHOD_LAMINAR, &
    & RM_FRICTION_METHOD_COLEBROOK, &
    & RM_FRICTION_METHOD_CLAMOND, &
    & RM_FRICTION_METHOD_BLASIUS, &
    & RM_FRICTION_METHOD_PRANDTL_VON_KARMAN_NIKURADSE, &
    & RM_FRICTION_METHOD_VON_KARMAN, &
    & RM_FRICTION_METHOD_MOODY, &
    & RM_FRICTION_METHOD_ALSHUL_1952, &
    & RM_FRICTION_METHOD_WOOD_1966, &
    & RM_FRICTION_METHOD_CHURCHILL_1973, &
    & RM_FRICTION_METHOD_ECK_1973, &
    & RM_FRICTION_METHOD_JAIN_1976, &
    & RM_FRICTION_METHOD_SWAMEE_JAIN_1976, &
    & RM_FRICTION_METHOD_CHURCHILL_1977, &
    & RM_FRICTION_METHOD_CHEN_1979, &
    & RM_FRICTION_METHOD_ROUND_1980, &
    & RM_FRICTION_METHOD_SHACHAM_1980, &
    & RM_FRICTION_METHOD_BARR_1981, &
    & RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_1, &
    & RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_2, &
    & RM_FRICTION_METHOD_HAALAND, &
    & RM_FRICTION_METHOD_SERGHIDES_1, &
    & RM_FRICTION_METHOD_SERGHIDES_2, &
    & RM_FRICTION_METHOD_TSAL_1989, &
    & RM_FRICTION_METHOD_MANADILLI_1997, &
    & RM_FRICTION_METHOD_ROMEO_2002, &
    & RM_FRICTION_METHOD_SONNAD_GOUDAR_2006, &
    & RM_FRICTION_METHOD_RAO_KUMAR_2007, &
    & RM_FRICTION_METHOD_BUZZELLI_2008, &
    & RM_FRICTION_METHOD_AVCI_KARAGOZ_2009, &
    & RM_FRICTION_METHOD_PAPAEVANGELO_2010, &
    & RM_FRICTION_METHOD_BRKIC_2011_1, &
    & RM_FRICTION_METHOD_BRKIC_2011_2, &
    & RM_FRICTION_METHOD_FANG_2011, &
    & RM_FRICTION_METHOD_COUNT, &
    & RM_FRICTION_LAMINAR_TRANSITION_PIPE
  public :: colebrook, &
    & colebrook_f32, &
    & clamond, &
    & clamond_f32, &
    & moody, &
    & moody_f32, &
    & alshul_1952, &
    & alshul_1952_f32, &
    & wood_1966, &
    & wood_1966_f32, &
    & churchill_1973, &
    & churchill_1973_f32, &
    & eck_1973, &
    & eck_1973_f32, &
    & jain_1976, &
    & jain_1976_f32, &
    & swamee_jain_1976, &
    & swamee_jain_1976_f32, &
    & churchill_1977, &
    & churchill_1977_f32, &
    & chen_1979, &
    & chen_1979_f32, &
    & round_1980, &
    & round_1980_f32, &
    & shacham_1980, &
    & shacham_1980_f32, &
    & barr_1981, &
    & barr_1981_f32, &
    & zigrang_sylvester_1, &
    & zigrang_sylvester_1_f32, &
    & zigrang_sylvester_2, &
    & zigrang_sylvester_2_f32, &
    & haaland, &
    & haaland_f32, &
    & serghides_1, &
    & serghides_1_f32, &
    & serghides_2, &
    & serghides_2_f32, &
    & tsal_1989, &
    & tsal_1989_f32, &
    & manadilli_1997, &
    & manadilli_1997_f32, &
    & romeo_2002, &
    & romeo_2002_f32, &
    & sonnad_goudar_2006, &
    & sonnad_goudar_2006_f32, &
    & rao_kumar_2007, &
    & rao_kumar_2007_f32, &
    & buzzelli_2008, &
    & buzzelli_2008_f32, &
    & avci_karagoz_2009, &
    & avci_karagoz_2009_f32, &
    & papaevangelo_2010, &
    & papaevangelo_2010_f32, &
    & brkic_2011_1, &
    & brkic_2011_1_f32, &
    & brkic_2011_2, &
    & brkic_2011_2_f32, &
    & fang_2011, &
    & fang_2011_f32, &
    & laminar, &
    & laminar_f32, &
    & blasius, &
    & blasius_f32, &
    & prandtl_von_karman_nikuradse, &
    & prandtl_von_karman_nikuradse_f32, &
    & von_karman, &
    & von_karman_f32, &
    & friction_factor, &
    & friction_factor_f32, &
    & friction_factor_with, &
    & friction_factor_with_f32, &
    & darcy_weisbach, &
    & darcy_weisbach_f32, &
    & one_phase_dp, &
    & one_phase_dp_f32, &
    & rectangular_laminar_product, &
    & rectangular_laminar_product_f32, &
    & annular_laminar_product, &
    & annular_laminar_product_f32, &
    & rectangular_hydraulic_diameter, &
    & rectangular_hydraulic_diameter_f32, &
    & annular_hydraulic_diameter, &
    & annular_hydraulic_diameter_f32
  ! BEGIN GENERATED measured-public
  public :: measured, measured_result, note_text, note_kind, note_input, &
    & RM_FRICTION_BAD_STD_DEV, RM_FRICTION_BAD_CORRELATION, RM_FRICTION_UNAVAILABLE, &
    & RM_FRICTION_NOTE_NEAR_LIMIT, RM_FRICTION_NOTE_UNAVAILABLE
  ! END GENERATED measured-public

  public :: status_kind, status_input, status_name, version, method_count, &
    & method_name, laminar_transition_pipe
  ! BEGIN GENERATED measured-types
  type :: measured
    ! A value with its standard deviation, in the units of the value (a temperature difference for a
    ! temperature). A standard deviation of 0 is an exact input.
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type measured

  type :: measured_result
    ! The output of a measured call: value, standard deviation, the note and the partial derivatives
    ! grad(1:n_grad). note is 0 for nothing to report; see note_kind, note_input and note_text.
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    integer(c_int32_t) :: note = 0_c_int32_t
    integer :: n_grad = 0
    real(c_double) :: grad(6) = 0.0_c_double
  end type measured_result

  interface colebrook
    module procedure colebrook, colebrook_m
  end interface colebrook
  interface clamond
    module procedure clamond, clamond_m
  end interface clamond
  interface moody
    module procedure moody, moody_m
  end interface moody
  interface alshul_1952
    module procedure alshul_1952, alshul_1952_m
  end interface alshul_1952
  interface wood_1966
    module procedure wood_1966, wood_1966_m
  end interface wood_1966
  interface churchill_1973
    module procedure churchill_1973, churchill_1973_m
  end interface churchill_1973
  interface eck_1973
    module procedure eck_1973, eck_1973_m
  end interface eck_1973
  interface jain_1976
    module procedure jain_1976, jain_1976_m
  end interface jain_1976
  interface swamee_jain_1976
    module procedure swamee_jain_1976, swamee_jain_1976_m
  end interface swamee_jain_1976
  interface churchill_1977
    module procedure churchill_1977, churchill_1977_m
  end interface churchill_1977
  interface chen_1979
    module procedure chen_1979, chen_1979_m
  end interface chen_1979
  interface round_1980
    module procedure round_1980, round_1980_m
  end interface round_1980
  interface shacham_1980
    module procedure shacham_1980, shacham_1980_m
  end interface shacham_1980
  interface barr_1981
    module procedure barr_1981, barr_1981_m
  end interface barr_1981
  interface zigrang_sylvester_1
    module procedure zigrang_sylvester_1, zigrang_sylvester_1_m
  end interface zigrang_sylvester_1
  interface zigrang_sylvester_2
    module procedure zigrang_sylvester_2, zigrang_sylvester_2_m
  end interface zigrang_sylvester_2
  interface haaland
    module procedure haaland, haaland_m
  end interface haaland
  interface serghides_1
    module procedure serghides_1, serghides_1_m
  end interface serghides_1
  interface serghides_2
    module procedure serghides_2, serghides_2_m
  end interface serghides_2
  interface tsal_1989
    module procedure tsal_1989, tsal_1989_m
  end interface tsal_1989
  interface manadilli_1997
    module procedure manadilli_1997, manadilli_1997_m
  end interface manadilli_1997
  interface romeo_2002
    module procedure romeo_2002, romeo_2002_m
  end interface romeo_2002
  interface sonnad_goudar_2006
    module procedure sonnad_goudar_2006, sonnad_goudar_2006_m
  end interface sonnad_goudar_2006
  interface rao_kumar_2007
    module procedure rao_kumar_2007, rao_kumar_2007_m
  end interface rao_kumar_2007
  interface buzzelli_2008
    module procedure buzzelli_2008, buzzelli_2008_m
  end interface buzzelli_2008
  interface avci_karagoz_2009
    module procedure avci_karagoz_2009, avci_karagoz_2009_m
  end interface avci_karagoz_2009
  interface papaevangelo_2010
    module procedure papaevangelo_2010, papaevangelo_2010_m
  end interface papaevangelo_2010
  interface brkic_2011_1
    module procedure brkic_2011_1, brkic_2011_1_m
  end interface brkic_2011_1
  interface brkic_2011_2
    module procedure brkic_2011_2, brkic_2011_2_m
  end interface brkic_2011_2
  interface fang_2011
    module procedure fang_2011, fang_2011_m
  end interface fang_2011
  interface friction_factor
    module procedure friction_factor, friction_factor_m
  end interface friction_factor
  interface laminar
    module procedure laminar, laminar_m
  end interface laminar
  interface blasius
    module procedure blasius, blasius_m
  end interface blasius
  interface prandtl_von_karman_nikuradse
    module procedure prandtl_von_karman_nikuradse, prandtl_von_karman_nikuradse_m
  end interface prandtl_von_karman_nikuradse
  interface von_karman
    module procedure von_karman, von_karman_m
  end interface von_karman
  interface darcy_weisbach
    module procedure darcy_weisbach, darcy_weisbach_m
  end interface darcy_weisbach
  interface one_phase_dp
    module procedure one_phase_dp, one_phase_dp_m
  end interface one_phase_dp
  interface rectangular_laminar_product
    module procedure rectangular_laminar_product, rectangular_laminar_product_m
  end interface rectangular_laminar_product
  interface annular_laminar_product
    module procedure annular_laminar_product, annular_laminar_product_m
  end interface annular_laminar_product
  interface rectangular_hydraulic_diameter
    module procedure rectangular_hydraulic_diameter, rectangular_hydraulic_diameter_m
  end interface rectangular_hydraulic_diameter
  interface annular_hydraulic_diameter
    module procedure annular_hydraulic_diameter, annular_hydraulic_diameter_m
  end interface annular_hydraulic_diameter
  interface friction_factor_with
    module procedure friction_factor_with, friction_factor_with_m
  end interface friction_factor_with
  ! END GENERATED measured-types

contains

  integer function pipe_pressure_drop(volume_flow, density, viscosity, diameter, roughness, length, gravity, out) &
    result(status)
    real(c_double), intent(in) :: volume_flow, density, viscosity, diameter, roughness, length, gravity
    type(pipe_output), intent(inout) :: out
    status = c_pipe_pressure_drop(volume_flow, density, viscosity, diameter, roughness, length, gravity, out)
  end function pipe_pressure_drop

  integer function colebrook(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_colebrook(re, ed, f))
  end function colebrook

  integer function colebrook_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_colebrook_f32(re, ed, f))
  end function colebrook_f32

  integer function clamond(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_clamond(re, ed, f))
  end function clamond

  integer function clamond_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_clamond_f32(re, ed, f))
  end function clamond_f32

  integer function moody(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_moody(re, ed, f))
  end function moody

  integer function moody_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_moody_f32(re, ed, f))
  end function moody_f32

  integer function alshul_1952(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_alshul_1952(re, ed, f))
  end function alshul_1952

  integer function alshul_1952_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_alshul_1952_f32(re, ed, f))
  end function alshul_1952_f32

  integer function wood_1966(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_wood_1966(re, ed, f))
  end function wood_1966

  integer function wood_1966_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_wood_1966_f32(re, ed, f))
  end function wood_1966_f32

  integer function churchill_1973(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_churchill_1973(re, ed, f))
  end function churchill_1973

  integer function churchill_1973_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_churchill_1973_f32(re, ed, f))
  end function churchill_1973_f32

  integer function eck_1973(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_eck_1973(re, ed, f))
  end function eck_1973

  integer function eck_1973_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_eck_1973_f32(re, ed, f))
  end function eck_1973_f32

  integer function jain_1976(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_jain_1976(re, ed, f))
  end function jain_1976

  integer function jain_1976_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_jain_1976_f32(re, ed, f))
  end function jain_1976_f32

  integer function swamee_jain_1976(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_swamee_jain_1976(re, ed, f))
  end function swamee_jain_1976

  integer function swamee_jain_1976_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_swamee_jain_1976_f32(re, ed, f))
  end function swamee_jain_1976_f32

  integer function churchill_1977(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_churchill_1977(re, ed, f))
  end function churchill_1977

  integer function churchill_1977_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_churchill_1977_f32(re, ed, f))
  end function churchill_1977_f32

  integer function chen_1979(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_chen_1979(re, ed, f))
  end function chen_1979

  integer function chen_1979_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_chen_1979_f32(re, ed, f))
  end function chen_1979_f32

  integer function round_1980(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_round_1980(re, ed, f))
  end function round_1980

  integer function round_1980_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_round_1980_f32(re, ed, f))
  end function round_1980_f32

  integer function shacham_1980(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_shacham_1980(re, ed, f))
  end function shacham_1980

  integer function shacham_1980_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_shacham_1980_f32(re, ed, f))
  end function shacham_1980_f32

  integer function barr_1981(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_barr_1981(re, ed, f))
  end function barr_1981

  integer function barr_1981_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_barr_1981_f32(re, ed, f))
  end function barr_1981_f32

  integer function zigrang_sylvester_1(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_zigrang_sylvester_1(re, ed, f))
  end function zigrang_sylvester_1

  integer function zigrang_sylvester_1_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_zigrang_sylvester_1_f32(re, ed, f))
  end function zigrang_sylvester_1_f32

  integer function zigrang_sylvester_2(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_zigrang_sylvester_2(re, ed, f))
  end function zigrang_sylvester_2

  integer function zigrang_sylvester_2_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_zigrang_sylvester_2_f32(re, ed, f))
  end function zigrang_sylvester_2_f32

  integer function haaland(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_haaland(re, ed, f))
  end function haaland

  integer function haaland_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_haaland_f32(re, ed, f))
  end function haaland_f32

  integer function serghides_1(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_serghides_1(re, ed, f))
  end function serghides_1

  integer function serghides_1_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_serghides_1_f32(re, ed, f))
  end function serghides_1_f32

  integer function serghides_2(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_serghides_2(re, ed, f))
  end function serghides_2

  integer function serghides_2_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_serghides_2_f32(re, ed, f))
  end function serghides_2_f32

  integer function tsal_1989(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_tsal_1989(re, ed, f))
  end function tsal_1989

  integer function tsal_1989_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_tsal_1989_f32(re, ed, f))
  end function tsal_1989_f32

  integer function manadilli_1997(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_manadilli_1997(re, ed, f))
  end function manadilli_1997

  integer function manadilli_1997_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_manadilli_1997_f32(re, ed, f))
  end function manadilli_1997_f32

  integer function romeo_2002(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_romeo_2002(re, ed, f))
  end function romeo_2002

  integer function romeo_2002_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_romeo_2002_f32(re, ed, f))
  end function romeo_2002_f32

  integer function sonnad_goudar_2006(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_sonnad_goudar_2006(re, ed, f))
  end function sonnad_goudar_2006

  integer function sonnad_goudar_2006_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_sonnad_goudar_2006_f32(re, ed, f))
  end function sonnad_goudar_2006_f32

  integer function rao_kumar_2007(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_rao_kumar_2007(re, ed, f))
  end function rao_kumar_2007

  integer function rao_kumar_2007_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_rao_kumar_2007_f32(re, ed, f))
  end function rao_kumar_2007_f32

  integer function buzzelli_2008(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_buzzelli_2008(re, ed, f))
  end function buzzelli_2008

  integer function buzzelli_2008_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_buzzelli_2008_f32(re, ed, f))
  end function buzzelli_2008_f32

  integer function avci_karagoz_2009(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_avci_karagoz_2009(re, ed, f))
  end function avci_karagoz_2009

  integer function avci_karagoz_2009_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_avci_karagoz_2009_f32(re, ed, f))
  end function avci_karagoz_2009_f32

  integer function papaevangelo_2010(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_papaevangelo_2010(re, ed, f))
  end function papaevangelo_2010

  integer function papaevangelo_2010_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_papaevangelo_2010_f32(re, ed, f))
  end function papaevangelo_2010_f32

  integer function brkic_2011_1(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_brkic_2011_1(re, ed, f))
  end function brkic_2011_1

  integer function brkic_2011_1_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_brkic_2011_1_f32(re, ed, f))
  end function brkic_2011_1_f32

  integer function brkic_2011_2(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_brkic_2011_2(re, ed, f))
  end function brkic_2011_2

  integer function brkic_2011_2_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_brkic_2011_2_f32(re, ed, f))
  end function brkic_2011_2_f32

  integer function fang_2011(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_fang_2011(re, ed, f))
  end function fang_2011

  integer function fang_2011_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_fang_2011_f32(re, ed, f))
  end function fang_2011_f32

  integer function laminar(re, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(inout) :: f
    status = int(c_laminar(re, f))
  end function laminar

  integer function laminar_f32(re, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(inout) :: f
    status = int(c_laminar_f32(re, f))
  end function laminar_f32

  integer function blasius(re, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(inout) :: f
    status = int(c_blasius(re, f))
  end function blasius

  integer function blasius_f32(re, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(inout) :: f
    status = int(c_blasius_f32(re, f))
  end function blasius_f32

  integer function prandtl_von_karman_nikuradse(re, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(inout) :: f
    status = int(c_prandtl_von_karman_nikuradse(re, f))
  end function prandtl_von_karman_nikuradse

  integer function prandtl_von_karman_nikuradse_f32(re, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(inout) :: f
    status = int(c_prandtl_von_karman_nikuradse_f32(re, f))
  end function prandtl_von_karman_nikuradse_f32

  integer function von_karman(ed, f) result(status)
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_von_karman(ed, f))
  end function von_karman

  integer function von_karman_f32(ed, f) result(status)
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_von_karman_f32(ed, f))
  end function von_karman_f32

  integer function friction_factor(re, ed, f) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_friction_factor(re, ed, f))
  end function friction_factor

  integer function friction_factor_f32(re, ed, f) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_friction_factor_f32(re, ed, f))
  end function friction_factor_f32

  integer function friction_factor_with(method, re, ed, f) result(status)
    integer(c_int32_t), intent(in) :: method
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: ed
    real(c_double), intent(inout) :: f
    status = int(c_friction_factor_with(method, re, ed, f))
  end function friction_factor_with

  integer function friction_factor_with_f32(method, re, ed, f) result(status)
    integer(c_int32_t), intent(in) :: method
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: ed
    real(c_float), intent(inout) :: f
    status = int(c_friction_factor_with_f32(method, re, ed, f))
  end function friction_factor_with_f32

  integer function darcy_weisbach(fd, l, d, rho, v, dp) result(status)
    real(c_double), intent(in) :: fd
    real(c_double), intent(in) :: l
    real(c_double), intent(in) :: d
    real(c_double), intent(in) :: rho
    real(c_double), intent(in) :: v
    real(c_double), intent(inout) :: dp
    status = int(c_darcy_weisbach(fd, l, d, rho, v, dp))
  end function darcy_weisbach

  integer function darcy_weisbach_f32(fd, l, d, rho, v, dp) result(status)
    real(c_float), intent(in) :: fd
    real(c_float), intent(in) :: l
    real(c_float), intent(in) :: d
    real(c_float), intent(in) :: rho
    real(c_float), intent(in) :: v
    real(c_float), intent(inout) :: dp
    status = int(c_darcy_weisbach_f32(fd, l, d, rho, v, dp))
  end function darcy_weisbach_f32

  integer function one_phase_dp(m, rho, mu, d, roughness, l, dp) result(status)
    real(c_double), intent(in) :: m
    real(c_double), intent(in) :: rho
    real(c_double), intent(in) :: mu
    real(c_double), intent(in) :: d
    real(c_double), intent(in) :: roughness
    real(c_double), intent(in) :: l
    real(c_double), intent(inout) :: dp
    status = int(c_one_phase_dp(m, rho, mu, d, roughness, l, dp))
  end function one_phase_dp

  integer function one_phase_dp_f32(m, rho, mu, d, roughness, l, dp) result(status)
    real(c_float), intent(in) :: m
    real(c_float), intent(in) :: rho
    real(c_float), intent(in) :: mu
    real(c_float), intent(in) :: d
    real(c_float), intent(in) :: roughness
    real(c_float), intent(in) :: l
    real(c_float), intent(inout) :: dp
    status = int(c_one_phase_dp_f32(m, rho, mu, d, roughness, l, dp))
  end function one_phase_dp_f32

  function from_c(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: i, n
    n = int(c_strlen(p))
    call c_f_pointer(p, a, [n])
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function from_c

  integer function status_kind(status)
    integer(c_int32_t), intent(in) :: status
    status_kind = int(c_status_kind(status))
  end function status_kind

  integer function status_input(status)
    integer(c_int32_t), intent(in) :: status
    status_input = int(c_status_input(status))
  end function status_input

  function status_name(status) result(s)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: s
    s = from_c(c_status_name(status))
  end function status_name

  function version() result(s)
    character(len=:), allocatable :: s
    s = from_c(c_version())
  end function version

  integer function method_count()
    method_count = int(c_method_count())
  end function method_count

  function method_name(method) result(s)
    integer(c_int32_t), intent(in) :: method
    character(len=:), allocatable :: s
    s = from_c(c_method_name(method))
  end function method_name

  integer function rectangular_laminar_product(aspect_ratio, f) result(status)
    real(c_double), intent(in) :: aspect_ratio
    real(c_double), intent(inout) :: f
    status = int(c_rectangular_laminar_product(aspect_ratio, f))
  end function rectangular_laminar_product

  integer function rectangular_laminar_product_f32(aspect_ratio, f) result(status)
    real(c_float), intent(in) :: aspect_ratio
    real(c_float), intent(inout) :: f
    status = int(c_rectangular_laminar_product_f32(aspect_ratio, f))
  end function rectangular_laminar_product_f32

  integer function annular_laminar_product(radius_ratio, f) result(status)
    real(c_double), intent(in) :: radius_ratio
    real(c_double), intent(inout) :: f
    status = int(c_annular_laminar_product(radius_ratio, f))
  end function annular_laminar_product

  integer function annular_laminar_product_f32(radius_ratio, f) result(status)
    real(c_float), intent(in) :: radius_ratio
    real(c_float), intent(inout) :: f
    status = int(c_annular_laminar_product_f32(radius_ratio, f))
  end function annular_laminar_product_f32

  integer function rectangular_hydraulic_diameter(width, height, d) result(status)
    real(c_double), intent(in) :: width, height
    real(c_double), intent(inout) :: d
    status = int(c_rectangular_hydraulic_diameter(width, height, d))
  end function rectangular_hydraulic_diameter

  integer function rectangular_hydraulic_diameter_f32(width, height, d) result(status)
    real(c_float), intent(in) :: width, height
    real(c_float), intent(inout) :: d
    status = int(c_rectangular_hydraulic_diameter_f32(width, height, d))
  end function rectangular_hydraulic_diameter_f32

  integer function annular_hydraulic_diameter(inner_radius, outer_radius, d) result(status)
    real(c_double), intent(in) :: inner_radius, outer_radius
    real(c_double), intent(inout) :: d
    status = int(c_annular_hydraulic_diameter(inner_radius, outer_radius, d))
  end function annular_hydraulic_diameter

  integer function annular_hydraulic_diameter_f32(inner_radius, outer_radius, d) result(status)
    real(c_float), intent(in) :: inner_radius, outer_radius
    real(c_float), intent(inout) :: d
    status = int(c_annular_hydraulic_diameter_f32(inner_radius, outer_radius, d))
  end function annular_hydraulic_diameter_f32

  real(c_double) function laminar_transition_pipe()
    laminar_transition_pipe = c_laminar_transition_pipe()
  end function laminar_transition_pipe

  ! BEGIN GENERATED measured-body
  function note_text(note) result(s)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: s
    type(c_ptr) :: p
    p = c_note_text(note)
    if (c_associated(p)) then
      s = from_c(p)
    else
      s = ''
    end if
  end function note_text

  integer function note_kind(note)
    integer(c_int32_t), intent(in) :: note
    note_kind = int(mod(note, 256_c_int32_t))
  end function note_kind

  integer function note_input(note)
    ! The 1-based position of the input the note names; 0 when it names none.
    integer(c_int32_t), intent(in) :: note
    note_input = int(note / 256_c_int32_t)
  end function note_input

  subroutine prepare(n, correlation, c, cp, ok)
    integer, intent(in) :: n
    real(c_double), intent(in), optional :: correlation(:, :)
    real(c_double), intent(out), target :: c(36)
    type(c_ptr), intent(out) :: cp
    logical, intent(out) :: ok
    ok = .true.
    cp = c_null_ptr
    c = 0.0_c_double
    if (.not. present(correlation)) return
    if (size(correlation, 1) /= n .or. size(correlation, 2) /= n) then
      ok = .false.
      return
    end if
    c(1:n * n) = reshape(transpose(correlation), [n * n])
    cp = c_loc(c)
  end subroutine prepare

  integer function finish(st, n, r, out, dp, detail)
    ! Copies a successful result to out; on any other status out is left as it was.
    integer(c_int32_t), intent(in) :: st
    integer, intent(in) :: n
    type(measured_result), intent(in) :: r
    type(measured_result), intent(inout) :: out
    type(c_ptr), intent(in) :: dp
    character(len=*), intent(inout), optional :: detail
    finish = int(st)
    if (present(detail)) then
      if (st /= 0_c_int32_t .and. c_associated(dp)) detail = from_c(dp)
    end if
    if (st /= 0_c_int32_t) return
    out = r
    out%n_grad = n
  end function finish

  integer function colebrook_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of colebrook: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_colebrook_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function colebrook_m

  integer function clamond_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of clamond: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_clamond_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function clamond_m

  integer function moody_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of moody: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_moody_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function moody_m

  integer function alshul_1952_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of alshul_1952: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_alshul_1952_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function alshul_1952_m

  integer function wood_1966_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of wood_1966: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_wood_1966_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function wood_1966_m

  integer function churchill_1973_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of churchill_1973: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_churchill_1973_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function churchill_1973_m

  integer function eck_1973_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of eck_1973: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_eck_1973_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function eck_1973_m

  integer function jain_1976_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of jain_1976: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_jain_1976_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function jain_1976_m

  integer function swamee_jain_1976_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of swamee_jain_1976: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_swamee_jain_1976_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function swamee_jain_1976_m

  integer function churchill_1977_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of churchill_1977: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_churchill_1977_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function churchill_1977_m

  integer function chen_1979_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of chen_1979: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_chen_1979_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function chen_1979_m

  integer function round_1980_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of round_1980: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_round_1980_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function round_1980_m

  integer function shacham_1980_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of shacham_1980: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_shacham_1980_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function shacham_1980_m

  integer function barr_1981_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of barr_1981: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_barr_1981_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function barr_1981_m

  integer function zigrang_sylvester_1_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of zigrang_sylvester_1: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_zigrang_sylvester_1_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function zigrang_sylvester_1_m

  integer function zigrang_sylvester_2_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of zigrang_sylvester_2: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_zigrang_sylvester_2_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function zigrang_sylvester_2_m

  integer function haaland_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of haaland: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_haaland_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function haaland_m

  integer function serghides_1_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of serghides_1: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_serghides_1_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function serghides_1_m

  integer function serghides_2_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of serghides_2: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_serghides_2_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function serghides_2_m

  integer function tsal_1989_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of tsal_1989: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_tsal_1989_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function tsal_1989_m

  integer function manadilli_1997_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of manadilli_1997: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_manadilli_1997_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function manadilli_1997_m

  integer function romeo_2002_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of romeo_2002: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_romeo_2002_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function romeo_2002_m

  integer function sonnad_goudar_2006_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of sonnad_goudar_2006: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_sonnad_goudar_2006_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function sonnad_goudar_2006_m

  integer function rao_kumar_2007_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of rao_kumar_2007: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_rao_kumar_2007_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function rao_kumar_2007_m

  integer function buzzelli_2008_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of buzzelli_2008: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_buzzelli_2008_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function buzzelli_2008_m

  integer function avci_karagoz_2009_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of avci_karagoz_2009: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_avci_karagoz_2009_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function avci_karagoz_2009_m

  integer function papaevangelo_2010_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of papaevangelo_2010: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_papaevangelo_2010_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function papaevangelo_2010_m

  integer function brkic_2011_1_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of brkic_2011_1: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_brkic_2011_1_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function brkic_2011_1_m

  integer function brkic_2011_2_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of brkic_2011_2: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_brkic_2011_2_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function brkic_2011_2_m

  integer function fang_2011_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of fang_2011: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_fang_2011_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function fang_2011_m

  integer function friction_factor_m(re, ed, out, correlation, detail) result(status)
    ! Measured form of friction_factor: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_friction_factor_propagate([re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function friction_factor_m

  integer function laminar_m(re, out, correlation, detail) result(status)
    ! Measured form of laminar: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(1, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_laminar_propagate([re%value], [re%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 1, r, out, dp, detail)
  end function laminar_m

  integer function blasius_m(re, out, correlation, detail) result(status)
    ! Measured form of blasius: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(1, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_blasius_propagate([re%value], [re%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 1, r, out, dp, detail)
  end function blasius_m

  integer function prandtl_von_karman_nikuradse_m(re, out, correlation, detail) result(status)
    ! Measured form of prandtl_von_karman_nikuradse: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: re
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(1, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_prandtl_von_karman_nikuradse_propagate([re%value], [re%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 1, r, out, dp, detail)
  end function prandtl_von_karman_nikuradse_m

  integer function von_karman_m(ed, out, correlation, detail) result(status)
    ! Measured form of von_karman: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(1, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_von_karman_propagate([ed%value], [ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 1, r, out, dp, detail)
  end function von_karman_m

  integer function darcy_weisbach_m(fd, l, d, rho, v, out, correlation, detail) result(status)
    ! Measured form of darcy_weisbach: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: fd, l, d, rho, v
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(5, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_darcy_weisbach_propagate([fd%value, l%value, d%value, rho%value, v%value], [fd%std_dev, l%std_dev, d%std_dev, rho%std_dev, v%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 5, r, out, dp, detail)
  end function darcy_weisbach_m

  integer function one_phase_dp_m(m, rho, mu, d, roughness, l, out, correlation, detail) result(status)
    ! Measured form of one_phase_dp: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: m, rho, mu, d, roughness, l
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(6, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_one_phase_dp_propagate([m%value, rho%value, mu%value, d%value, roughness%value, l%value], [m%std_dev, rho%std_dev, mu%std_dev, d%std_dev, roughness%std_dev, l%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 6, r, out, dp, detail)
  end function one_phase_dp_m

  integer function rectangular_laminar_product_m(aspect_ratio, out, correlation, detail) result(status)
    ! Measured form of rectangular_laminar_product: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: aspect_ratio
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(1, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_rectangular_laminar_product_propagate([aspect_ratio%value], [aspect_ratio%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 1, r, out, dp, detail)
  end function rectangular_laminar_product_m

  integer function annular_laminar_product_m(radius_ratio, out, correlation, detail) result(status)
    ! Measured form of annular_laminar_product: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: radius_ratio
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(1, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_annular_laminar_product_propagate([radius_ratio%value], [radius_ratio%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 1, r, out, dp, detail)
  end function annular_laminar_product_m

  integer function rectangular_hydraulic_diameter_m(width, height, out, correlation, detail) result(status)
    ! Measured form of rectangular_hydraulic_diameter: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: width, height
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_rectangular_hydraulic_diameter_propagate([width%value, height%value], [width%std_dev, height%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function rectangular_hydraulic_diameter_m

  integer function annular_hydraulic_diameter_m(inner_radius, outer_radius, out, correlation, detail) result(status)
    ! Measured form of annular_hydraulic_diameter: plain arguments in order, each real as a measured value.
    type(measured), intent(in) :: inner_radius, outer_radius
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_annular_hydraulic_diameter_propagate([inner_radius%value, outer_radius%value], [inner_radius%std_dev, outer_radius%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function annular_hydraulic_diameter_m

  integer function friction_factor_with_m(method, re, ed, out, correlation, detail) result(status)
    ! Measured form of friction_factor_with: plain arguments in order, each real as a measured value.
    integer(c_int32_t), intent(in) :: method
    type(measured), intent(in) :: re, ed
    type(measured_result), intent(inout) :: out
    real(c_double), intent(in), optional :: correlation(:, :)
    character(len=*), intent(inout), optional :: detail
    type(measured_result) :: r
    real(c_double), target :: c(36)
    type(c_ptr) :: cp, dp
    logical :: ok
    integer(c_int32_t) :: st
    call prepare(2, correlation, c, cp, ok)
    if (.not. ok) then
      status = int(RM_FRICTION_BAD_CORRELATION)
      if (present(detail)) detail = 'correlation'
      return
    end if
    dp = c_null_ptr
    st = c_friction_factor_with_propagate(method, [re%value, ed%value], [re%std_dev, ed%std_dev], cp, r%value, r%std_dev, r%note, r%grad, dp)
    status = finish(st, 2, r, out, dp, detail)
  end function friction_factor_with_m
  ! END GENERATED measured-body

end module ricemath_fluid_friction
