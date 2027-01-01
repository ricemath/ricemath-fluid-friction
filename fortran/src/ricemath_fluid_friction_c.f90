module ricemath_fluid_friction_c
  ! Raw interfaces to the C library (capi/include/ricemath_fluid_friction.h).
  use, intrinsic :: iso_c_binding
  implicit none
  public

  integer(c_int32_t), parameter :: RM_FRICTION_OK = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_INVALID_INPUT = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_NO_VALUE = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_NULL_POINTER = 3_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_PANIC = 4_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_UNKNOWN_ERROR = 5_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_UNKNOWN_METHOD = 6_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_LAMINAR = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_COLEBROOK = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_CLAMOND = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_BLASIUS = 3_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_PRANDTL_VON_KARMAN_NIKURADSE = 4_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_VON_KARMAN = 5_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_MOODY = 6_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_ALSHUL_1952 = 7_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_WOOD_1966 = 8_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_CHURCHILL_1973 = 9_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_ECK_1973 = 10_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_JAIN_1976 = 11_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_SWAMEE_JAIN_1976 = 12_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_CHURCHILL_1977 = 13_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_CHEN_1979 = 14_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_ROUND_1980 = 15_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_SHACHAM_1980 = 16_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_BARR_1981 = 17_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_1 = 18_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_2 = 19_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_HAALAND = 20_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_SERGHIDES_1 = 21_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_SERGHIDES_2 = 22_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_TSAL_1989 = 23_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_MANADILLI_1997 = 24_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_ROMEO_2002 = 25_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_SONNAD_GOUDAR_2006 = 26_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_RAO_KUMAR_2007 = 27_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_BUZZELLI_2008 = 28_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_AVCI_KARAGOZ_2009 = 29_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_PAPAEVANGELO_2010 = 30_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_BRKIC_2011_1 = 31_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_BRKIC_2011_2 = 32_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_FANG_2011 = 33_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_METHOD_COUNT = 34_c_int32_t
  real(c_double), parameter :: RM_FRICTION_LAMINAR_TRANSITION_PIPE = 2040.0_c_double

  type, bind(C) :: pipe_output
    real(c_double) :: velocity, reynolds, relative_roughness, friction_factor
    real(c_double) :: pressure_drop, head_loss, pressure_gradient, pumping_power
    integer(c_int32_t) :: regime
  end type pipe_output

  interface
    integer(c_int32_t) function c_pipe_pressure_drop(volume_flow, density, viscosity, diameter, &
                                                    roughness, length, gravity, out) &
      bind(C, name="rm_friction_pipe_pressure_drop")
      import :: c_double, c_int32_t, pipe_output
      real(c_double), value :: volume_flow, density, viscosity, diameter, roughness, length, gravity
      type(pipe_output), intent(inout) :: out
    end function c_pipe_pressure_drop
    integer(c_size_t) function c_strlen(s) bind(C, name="strlen")
      import :: c_ptr, c_size_t
      type(c_ptr), value :: s
    end function c_strlen
    integer(c_int32_t) function c_colebrook(re, ed, out) &
      & bind(C, name="rm_friction_colebrook")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_colebrook
    integer(c_int32_t) function c_colebrook_f32(re, ed, out) &
      & bind(C, name="rm_friction_colebrook_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_colebrook_f32
    integer(c_int32_t) function c_clamond(re, ed, out) &
      & bind(C, name="rm_friction_clamond")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_clamond
    integer(c_int32_t) function c_clamond_f32(re, ed, out) &
      & bind(C, name="rm_friction_clamond_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_clamond_f32
    integer(c_int32_t) function c_moody(re, ed, out) &
      & bind(C, name="rm_friction_moody")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_moody
    integer(c_int32_t) function c_moody_f32(re, ed, out) &
      & bind(C, name="rm_friction_moody_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_moody_f32
    integer(c_int32_t) function c_alshul_1952(re, ed, out) &
      & bind(C, name="rm_friction_alshul_1952")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_alshul_1952
    integer(c_int32_t) function c_alshul_1952_f32(re, ed, out) &
      & bind(C, name="rm_friction_alshul_1952_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_alshul_1952_f32
    integer(c_int32_t) function c_wood_1966(re, ed, out) &
      & bind(C, name="rm_friction_wood_1966")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_wood_1966
    integer(c_int32_t) function c_wood_1966_f32(re, ed, out) &
      & bind(C, name="rm_friction_wood_1966_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_wood_1966_f32
    integer(c_int32_t) function c_churchill_1973(re, ed, out) &
      & bind(C, name="rm_friction_churchill_1973")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_churchill_1973
    integer(c_int32_t) function c_churchill_1973_f32(re, ed, out) &
      & bind(C, name="rm_friction_churchill_1973_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_churchill_1973_f32
    integer(c_int32_t) function c_eck_1973(re, ed, out) &
      & bind(C, name="rm_friction_eck_1973")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_eck_1973
    integer(c_int32_t) function c_eck_1973_f32(re, ed, out) &
      & bind(C, name="rm_friction_eck_1973_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_eck_1973_f32
    integer(c_int32_t) function c_jain_1976(re, ed, out) &
      & bind(C, name="rm_friction_jain_1976")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_jain_1976
    integer(c_int32_t) function c_jain_1976_f32(re, ed, out) &
      & bind(C, name="rm_friction_jain_1976_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_jain_1976_f32
    integer(c_int32_t) function c_swamee_jain_1976(re, ed, out) &
      & bind(C, name="rm_friction_swamee_jain_1976")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_swamee_jain_1976
    integer(c_int32_t) function c_swamee_jain_1976_f32(re, ed, out) &
      & bind(C, name="rm_friction_swamee_jain_1976_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_swamee_jain_1976_f32
    integer(c_int32_t) function c_churchill_1977(re, ed, out) &
      & bind(C, name="rm_friction_churchill_1977")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_churchill_1977
    integer(c_int32_t) function c_churchill_1977_f32(re, ed, out) &
      & bind(C, name="rm_friction_churchill_1977_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_churchill_1977_f32
    integer(c_int32_t) function c_chen_1979(re, ed, out) &
      & bind(C, name="rm_friction_chen_1979")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_chen_1979
    integer(c_int32_t) function c_chen_1979_f32(re, ed, out) &
      & bind(C, name="rm_friction_chen_1979_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_chen_1979_f32
    integer(c_int32_t) function c_round_1980(re, ed, out) &
      & bind(C, name="rm_friction_round_1980")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_round_1980
    integer(c_int32_t) function c_round_1980_f32(re, ed, out) &
      & bind(C, name="rm_friction_round_1980_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_round_1980_f32
    integer(c_int32_t) function c_shacham_1980(re, ed, out) &
      & bind(C, name="rm_friction_shacham_1980")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_shacham_1980
    integer(c_int32_t) function c_shacham_1980_f32(re, ed, out) &
      & bind(C, name="rm_friction_shacham_1980_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_shacham_1980_f32
    integer(c_int32_t) function c_barr_1981(re, ed, out) &
      & bind(C, name="rm_friction_barr_1981")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_barr_1981
    integer(c_int32_t) function c_barr_1981_f32(re, ed, out) &
      & bind(C, name="rm_friction_barr_1981_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_barr_1981_f32
    integer(c_int32_t) function c_zigrang_sylvester_1(re, ed, out) &
      & bind(C, name="rm_friction_zigrang_sylvester_1")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_zigrang_sylvester_1
    integer(c_int32_t) function c_zigrang_sylvester_1_f32(re, ed, out) &
      & bind(C, name="rm_friction_zigrang_sylvester_1_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_zigrang_sylvester_1_f32
    integer(c_int32_t) function c_zigrang_sylvester_2(re, ed, out) &
      & bind(C, name="rm_friction_zigrang_sylvester_2")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_zigrang_sylvester_2
    integer(c_int32_t) function c_zigrang_sylvester_2_f32(re, ed, out) &
      & bind(C, name="rm_friction_zigrang_sylvester_2_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_zigrang_sylvester_2_f32
    integer(c_int32_t) function c_haaland(re, ed, out) &
      & bind(C, name="rm_friction_haaland")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_haaland
    integer(c_int32_t) function c_haaland_f32(re, ed, out) &
      & bind(C, name="rm_friction_haaland_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_haaland_f32
    integer(c_int32_t) function c_serghides_1(re, ed, out) &
      & bind(C, name="rm_friction_serghides_1")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_serghides_1
    integer(c_int32_t) function c_serghides_1_f32(re, ed, out) &
      & bind(C, name="rm_friction_serghides_1_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_serghides_1_f32
    integer(c_int32_t) function c_serghides_2(re, ed, out) &
      & bind(C, name="rm_friction_serghides_2")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_serghides_2
    integer(c_int32_t) function c_serghides_2_f32(re, ed, out) &
      & bind(C, name="rm_friction_serghides_2_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_serghides_2_f32
    integer(c_int32_t) function c_tsal_1989(re, ed, out) &
      & bind(C, name="rm_friction_tsal_1989")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_tsal_1989
    integer(c_int32_t) function c_tsal_1989_f32(re, ed, out) &
      & bind(C, name="rm_friction_tsal_1989_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_tsal_1989_f32
    integer(c_int32_t) function c_manadilli_1997(re, ed, out) &
      & bind(C, name="rm_friction_manadilli_1997")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_manadilli_1997
    integer(c_int32_t) function c_manadilli_1997_f32(re, ed, out) &
      & bind(C, name="rm_friction_manadilli_1997_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_manadilli_1997_f32
    integer(c_int32_t) function c_romeo_2002(re, ed, out) &
      & bind(C, name="rm_friction_romeo_2002")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_romeo_2002
    integer(c_int32_t) function c_romeo_2002_f32(re, ed, out) &
      & bind(C, name="rm_friction_romeo_2002_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_romeo_2002_f32
    integer(c_int32_t) function c_sonnad_goudar_2006(re, ed, out) &
      & bind(C, name="rm_friction_sonnad_goudar_2006")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_sonnad_goudar_2006
    integer(c_int32_t) function c_sonnad_goudar_2006_f32(re, ed, out) &
      & bind(C, name="rm_friction_sonnad_goudar_2006_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_sonnad_goudar_2006_f32
    integer(c_int32_t) function c_rao_kumar_2007(re, ed, out) &
      & bind(C, name="rm_friction_rao_kumar_2007")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_rao_kumar_2007
    integer(c_int32_t) function c_rao_kumar_2007_f32(re, ed, out) &
      & bind(C, name="rm_friction_rao_kumar_2007_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_rao_kumar_2007_f32
    integer(c_int32_t) function c_buzzelli_2008(re, ed, out) &
      & bind(C, name="rm_friction_buzzelli_2008")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_buzzelli_2008
    integer(c_int32_t) function c_buzzelli_2008_f32(re, ed, out) &
      & bind(C, name="rm_friction_buzzelli_2008_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_buzzelli_2008_f32
    integer(c_int32_t) function c_avci_karagoz_2009(re, ed, out) &
      & bind(C, name="rm_friction_avci_karagoz_2009")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_avci_karagoz_2009
    integer(c_int32_t) function c_avci_karagoz_2009_f32(re, ed, out) &
      & bind(C, name="rm_friction_avci_karagoz_2009_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_avci_karagoz_2009_f32
    integer(c_int32_t) function c_papaevangelo_2010(re, ed, out) &
      & bind(C, name="rm_friction_papaevangelo_2010")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_papaevangelo_2010
    integer(c_int32_t) function c_papaevangelo_2010_f32(re, ed, out) &
      & bind(C, name="rm_friction_papaevangelo_2010_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_papaevangelo_2010_f32
    integer(c_int32_t) function c_brkic_2011_1(re, ed, out) &
      & bind(C, name="rm_friction_brkic_2011_1")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_brkic_2011_1
    integer(c_int32_t) function c_brkic_2011_1_f32(re, ed, out) &
      & bind(C, name="rm_friction_brkic_2011_1_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_brkic_2011_1_f32
    integer(c_int32_t) function c_brkic_2011_2(re, ed, out) &
      & bind(C, name="rm_friction_brkic_2011_2")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_brkic_2011_2
    integer(c_int32_t) function c_brkic_2011_2_f32(re, ed, out) &
      & bind(C, name="rm_friction_brkic_2011_2_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_brkic_2011_2_f32
    integer(c_int32_t) function c_fang_2011(re, ed, out) &
      & bind(C, name="rm_friction_fang_2011")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_fang_2011
    integer(c_int32_t) function c_fang_2011_f32(re, ed, out) &
      & bind(C, name="rm_friction_fang_2011_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_fang_2011_f32
    integer(c_int32_t) function c_laminar(re, out) &
      & bind(C, name="rm_friction_laminar")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), intent(inout) :: out
    end function c_laminar
    integer(c_int32_t) function c_laminar_f32(re, out) &
      & bind(C, name="rm_friction_laminar_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), intent(inout) :: out
    end function c_laminar_f32
    integer(c_int32_t) function c_blasius(re, out) &
      & bind(C, name="rm_friction_blasius")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), intent(inout) :: out
    end function c_blasius
    integer(c_int32_t) function c_blasius_f32(re, out) &
      & bind(C, name="rm_friction_blasius_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), intent(inout) :: out
    end function c_blasius_f32
    integer(c_int32_t) function c_prandtl_von_karman_nikuradse(re, out) &
      & bind(C, name="rm_friction_prandtl_von_karman_nikuradse")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), intent(inout) :: out
    end function c_prandtl_von_karman_nikuradse
    integer(c_int32_t) function c_prandtl_von_karman_nikuradse_f32(re, out) &
      & bind(C, name="rm_friction_prandtl_von_karman_nikuradse_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), intent(inout) :: out
    end function c_prandtl_von_karman_nikuradse_f32
    integer(c_int32_t) function c_von_karman(ed, out) &
      & bind(C, name="rm_friction_von_karman")
      import :: c_double, c_int32_t
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_von_karman
    integer(c_int32_t) function c_von_karman_f32(ed, out) &
      & bind(C, name="rm_friction_von_karman_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_von_karman_f32
    integer(c_int32_t) function c_friction_factor(re, ed, out) &
      & bind(C, name="rm_friction_friction_factor")
      import :: c_double, c_int32_t
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_friction_factor
    integer(c_int32_t) function c_friction_factor_f32(re, ed, out) &
      & bind(C, name="rm_friction_friction_factor_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_friction_factor_f32
    integer(c_int32_t) function c_friction_factor_with(method, re, ed, out) &
      & bind(C, name="rm_friction_friction_factor_with")
      import :: c_double, c_int32_t
      integer(c_int32_t), value :: method
      real(c_double), value :: re
      real(c_double), value :: ed
      real(c_double), intent(inout) :: out
    end function c_friction_factor_with
    integer(c_int32_t) function c_friction_factor_with_f32(method, re, ed, out) &
      & bind(C, name="rm_friction_friction_factor_with_f32")
      import :: c_float, c_int32_t
      integer(c_int32_t), value :: method
      real(c_float), value :: re
      real(c_float), value :: ed
      real(c_float), intent(inout) :: out
    end function c_friction_factor_with_f32
    integer(c_int32_t) function c_darcy_weisbach(fd, l, d, rho, v, out) &
      & bind(C, name="rm_friction_darcy_weisbach")
      import :: c_double, c_int32_t
      real(c_double), value :: fd
      real(c_double), value :: l
      real(c_double), value :: d
      real(c_double), value :: rho
      real(c_double), value :: v
      real(c_double), intent(inout) :: out
    end function c_darcy_weisbach
    integer(c_int32_t) function c_darcy_weisbach_f32(fd, l, d, rho, v, out) &
      & bind(C, name="rm_friction_darcy_weisbach_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: fd
      real(c_float), value :: l
      real(c_float), value :: d
      real(c_float), value :: rho
      real(c_float), value :: v
      real(c_float), intent(inout) :: out
    end function c_darcy_weisbach_f32
    integer(c_int32_t) function c_one_phase_dp(m, rho, mu, d, roughness, l, out) &
      & bind(C, name="rm_friction_one_phase_dp")
      import :: c_double, c_int32_t
      real(c_double), value :: m
      real(c_double), value :: rho
      real(c_double), value :: mu
      real(c_double), value :: d
      real(c_double), value :: roughness
      real(c_double), value :: l
      real(c_double), intent(inout) :: out
    end function c_one_phase_dp
    integer(c_int32_t) function c_one_phase_dp_f32(m, rho, mu, d, roughness, l, out) &
      & bind(C, name="rm_friction_one_phase_dp_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: m
      real(c_float), value :: rho
      real(c_float), value :: mu
      real(c_float), value :: d
      real(c_float), value :: roughness
      real(c_float), value :: l
      real(c_float), intent(inout) :: out
    end function c_one_phase_dp_f32
    integer(c_int32_t) function c_status_kind(status) &
      & bind(C, name="rm_friction_status_kind")
      import :: c_int32_t
      integer(c_int32_t), value :: status
    end function c_status_kind
    integer(c_int32_t) function c_status_input(status) &
      & bind(C, name="rm_friction_status_input")
      import :: c_int32_t
      integer(c_int32_t), value :: status
    end function c_status_input
    type(c_ptr) function c_status_name(status) &
      & bind(C, name="rm_friction_status_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: status
    end function c_status_name
    type(c_ptr) function c_version() &
      & bind(C, name="rm_friction_version")
      import :: c_ptr
    end function c_version
    integer(c_int32_t) function c_method_count() &
      & bind(C, name="rm_friction_method_count")
      import :: c_int32_t
    end function c_method_count
    type(c_ptr) function c_method_name(method) &
      & bind(C, name="rm_friction_method_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: method
    end function c_method_name
    integer(c_int32_t) function c_rectangular_laminar_product(aspect_ratio, out) &
      & bind(C, name="rm_friction_rectangular_laminar_product")
      import :: c_double, c_int32_t
      real(c_double), value :: aspect_ratio
      real(c_double), intent(inout) :: out
    end function c_rectangular_laminar_product
    integer(c_int32_t) function c_rectangular_laminar_product_f32(aspect_ratio, out) &
      & bind(C, name="rm_friction_rectangular_laminar_product_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: aspect_ratio
      real(c_float), intent(inout) :: out
    end function c_rectangular_laminar_product_f32
    integer(c_int32_t) function c_annular_laminar_product(radius_ratio, out) &
      & bind(C, name="rm_friction_annular_laminar_product")
      import :: c_double, c_int32_t
      real(c_double), value :: radius_ratio
      real(c_double), intent(inout) :: out
    end function c_annular_laminar_product
    integer(c_int32_t) function c_annular_laminar_product_f32(radius_ratio, out) &
      & bind(C, name="rm_friction_annular_laminar_product_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: radius_ratio
      real(c_float), intent(inout) :: out
    end function c_annular_laminar_product_f32
    integer(c_int32_t) function c_rectangular_hydraulic_diameter(width, height, out) &
      & bind(C, name="rm_friction_rectangular_hydraulic_diameter")
      import :: c_double, c_int32_t
      real(c_double), value :: width
      real(c_double), value :: height
      real(c_double), intent(inout) :: out
    end function c_rectangular_hydraulic_diameter
    integer(c_int32_t) function c_rectangular_hydraulic_diameter_f32(width, height, out) &
      & bind(C, name="rm_friction_rectangular_hydraulic_diameter_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: width
      real(c_float), value :: height
      real(c_float), intent(inout) :: out
    end function c_rectangular_hydraulic_diameter_f32
    integer(c_int32_t) function c_annular_hydraulic_diameter(inner_radius, outer_radius, out) &
      & bind(C, name="rm_friction_annular_hydraulic_diameter")
      import :: c_double, c_int32_t
      real(c_double), value :: inner_radius
      real(c_double), value :: outer_radius
      real(c_double), intent(inout) :: out
    end function c_annular_hydraulic_diameter
    integer(c_int32_t) function c_annular_hydraulic_diameter_f32(inner_radius, outer_radius, out) &
      & bind(C, name="rm_friction_annular_hydraulic_diameter_f32")
      import :: c_float, c_int32_t
      real(c_float), value :: inner_radius
      real(c_float), value :: outer_radius
      real(c_float), intent(inout) :: out
    end function c_annular_hydraulic_diameter_f32
    real(c_double) function c_laminar_transition_pipe() &
      & bind(C, name="rm_friction_laminar_transition_pipe")
      import :: c_double
    end function c_laminar_transition_pipe
  end interface

  ! BEGIN GENERATED measured
  ! Raw _propagate interfaces (capi/include/ricemath_fluid_friction_uncertain.h).
  integer(c_int32_t), parameter :: RM_FRICTION_BAD_STD_DEV = 7_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_BAD_CORRELATION = 8_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_UNAVAILABLE = 9_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_NOTE_NEAR_LIMIT = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_FRICTION_NOTE_UNAVAILABLE = 2_c_int32_t
  interface
    type(c_ptr) function c_note_text(note) bind(C, name="rm_friction_note_text")
      import :: c_ptr, c_int32_t
      integer(c_int32_t), value :: note
    end function c_note_text
    integer(c_int32_t) function c_colebrook_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_colebrook_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_colebrook_propagate
    integer(c_int32_t) function c_clamond_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_clamond_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_clamond_propagate
    integer(c_int32_t) function c_moody_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_moody_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_moody_propagate
    integer(c_int32_t) function c_alshul_1952_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_alshul_1952_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_alshul_1952_propagate
    integer(c_int32_t) function c_wood_1966_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_wood_1966_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_wood_1966_propagate
    integer(c_int32_t) function c_churchill_1973_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_churchill_1973_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_churchill_1973_propagate
    integer(c_int32_t) function c_eck_1973_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_eck_1973_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_eck_1973_propagate
    integer(c_int32_t) function c_jain_1976_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_jain_1976_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_jain_1976_propagate
    integer(c_int32_t) function c_swamee_jain_1976_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_swamee_jain_1976_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_swamee_jain_1976_propagate
    integer(c_int32_t) function c_churchill_1977_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_churchill_1977_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_churchill_1977_propagate
    integer(c_int32_t) function c_chen_1979_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_chen_1979_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_chen_1979_propagate
    integer(c_int32_t) function c_round_1980_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_round_1980_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_round_1980_propagate
    integer(c_int32_t) function c_shacham_1980_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_shacham_1980_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_shacham_1980_propagate
    integer(c_int32_t) function c_barr_1981_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_barr_1981_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_barr_1981_propagate
    integer(c_int32_t) function c_zigrang_sylvester_1_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_zigrang_sylvester_1_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_zigrang_sylvester_1_propagate
    integer(c_int32_t) function c_zigrang_sylvester_2_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_zigrang_sylvester_2_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_zigrang_sylvester_2_propagate
    integer(c_int32_t) function c_haaland_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_haaland_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_haaland_propagate
    integer(c_int32_t) function c_serghides_1_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_serghides_1_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_serghides_1_propagate
    integer(c_int32_t) function c_serghides_2_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_serghides_2_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_serghides_2_propagate
    integer(c_int32_t) function c_tsal_1989_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_tsal_1989_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_tsal_1989_propagate
    integer(c_int32_t) function c_manadilli_1997_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_manadilli_1997_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_manadilli_1997_propagate
    integer(c_int32_t) function c_romeo_2002_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_romeo_2002_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_romeo_2002_propagate
    integer(c_int32_t) function c_sonnad_goudar_2006_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_sonnad_goudar_2006_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_sonnad_goudar_2006_propagate
    integer(c_int32_t) function c_rao_kumar_2007_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_rao_kumar_2007_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_rao_kumar_2007_propagate
    integer(c_int32_t) function c_buzzelli_2008_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_buzzelli_2008_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_buzzelli_2008_propagate
    integer(c_int32_t) function c_avci_karagoz_2009_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_avci_karagoz_2009_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_avci_karagoz_2009_propagate
    integer(c_int32_t) function c_papaevangelo_2010_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_papaevangelo_2010_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_papaevangelo_2010_propagate
    integer(c_int32_t) function c_brkic_2011_1_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_brkic_2011_1_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_brkic_2011_1_propagate
    integer(c_int32_t) function c_brkic_2011_2_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_brkic_2011_2_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_brkic_2011_2_propagate
    integer(c_int32_t) function c_fang_2011_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_fang_2011_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_fang_2011_propagate
    integer(c_int32_t) function c_friction_factor_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_friction_factor_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_friction_factor_propagate
    integer(c_int32_t) function c_laminar_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_laminar_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_laminar_propagate
    integer(c_int32_t) function c_blasius_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_blasius_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_blasius_propagate
    integer(c_int32_t) function c_prandtl_von_karman_nikuradse_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_prandtl_von_karman_nikuradse_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_prandtl_von_karman_nikuradse_propagate
    integer(c_int32_t) function c_von_karman_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_von_karman_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_von_karman_propagate
    integer(c_int32_t) function c_darcy_weisbach_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_darcy_weisbach_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_darcy_weisbach_propagate
    integer(c_int32_t) function c_one_phase_dp_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_one_phase_dp_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_one_phase_dp_propagate
    integer(c_int32_t) function c_rectangular_laminar_product_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_rectangular_laminar_product_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_rectangular_laminar_product_propagate
    integer(c_int32_t) function c_annular_laminar_product_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_annular_laminar_product_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_annular_laminar_product_propagate
    integer(c_int32_t) function c_rectangular_hydraulic_diameter_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_rectangular_hydraulic_diameter_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_rectangular_hydraulic_diameter_propagate
    integer(c_int32_t) function c_annular_hydraulic_diameter_propagate(x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_annular_hydraulic_diameter_propagate")
      import :: c_double, c_int32_t, c_ptr
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_annular_hydraulic_diameter_propagate
    integer(c_int32_t) function c_friction_factor_with_propagate(method, x, sd, corr, v, s, note, grad, detail) &
      & bind(C, name="rm_friction_friction_factor_with_propagate")
      import :: c_double, c_int32_t, c_ptr
      integer(c_int32_t), value :: method
      real(c_double), intent(in) :: x(*), sd(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: v, s, grad(*)
      integer(c_int32_t), intent(out) :: note
      type(c_ptr), intent(inout) :: detail
    end function c_friction_factor_with_propagate
  end interface
  ! END GENERATED measured

end module ricemath_fluid_friction_c
