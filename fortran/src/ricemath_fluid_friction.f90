module ricemath_fluid_friction
  ! Fortran binding of the ricemath fluid friction C library.
  ! A value function returns a status; 0 is success. On any other status the result
  ! argument is left as it was and the program goes on.
  use, intrinsic :: iso_c_binding
  use ricemath_fluid_friction_c
  implicit none
  private
  public :: c_double, c_float, c_int32_t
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
  public :: status_kind, status_input, status_name, version, method_count, &
    & method_name, laminar_transition_pipe

contains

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

end module ricemath_fluid_friction
