program replay
  ! Replays the cases of the repository tables through the Fortran binding.
  ! The folder of the tables comes from the environment variable RICEMATH_FIXTURES.
  use, intrinsic :: ieee_arithmetic
  use ricemath_fluid_friction
  use direct_calls
  implicit none

  integer :: failures
  character(len=:), allocatable :: dir

  failures = 0
  dir = fixture_dir()
  call replay_friction(dir // '/friction.tsv', .false.)
  call replay_friction(dir // '/friction_f32.tsv', .true.)
  call replay_pressure(dir // '/pressure.tsv', .false.)
  call replay_pressure(dir // '/pressure_f32.tsv', .true.)
  call check_rejections()
  call check_info()

  if (failures > 0) then
    print '(a, i0, a)', 'FAILED: ', failures, ' checks'
    error stop 1
  end if
  print '(a)', 'replay: all checks passed'

contains

  function fixture_dir() result(d)
    character(len=:), allocatable :: d
    character(len=1024) :: buf
    integer :: n, st
    logical :: found
    call get_environment_variable('RICEMATH_FIXTURES', buf, n, st)
    if (st /= 0) then
      d = '../tests/fixtures'
      inquire (file='tests/fixtures/friction.tsv', exist=found)
      if (found) d = 'tests/fixtures'
    else
      d = buf(1:n)
    end if
  end function fixture_dir

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 30) print '(a)', 'FAIL: ' // text
  end subroutine fail

  ! Split a line at tabs. Returns the number of fields.
  subroutine split_tabs(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    start = 1
    fields = ''
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == char(9)) then
        if (n < size(fields)) then
          n = n + 1
          fields(n) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  ! A number field; present is false for '-'.
  subroutine number(field, value, present)
    character(len=*), intent(in) :: field
    real(c_double), intent(out) :: value
    logical, intent(out) :: present
    integer :: st
    value = 0.0_c_double
    present = trim(field) /= '-'
    if (present) then
      read (field, *, iostat=st) value
      if (st /= 0) then
        call fail('bad number ' // trim(field))
        present = .false.
      end if
    end if
  end subroutine number

  subroutine open_table(path, unit)
    character(len=*), intent(in) :: path
    integer, intent(out) :: unit
    integer :: st
    open (newunit=unit, file=path, status='old', action='read', iostat=st)
    if (st /= 0) then
      print '(a)', 'cannot open ' // path
      error stop 2
    end if
  end subroutine open_table

  subroutine replay_friction(path, single)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    character(len=2048) :: line
    character(len=64) :: fld(10)
    integer :: unit, st, n, rows, id, m, status, status2, kind_of
    real(c_double) :: re, ed, o, x, k, eps, y, dummy
    real(c_double) :: ref
    real(c_float) :: f32, g32
    real(c_double) :: f64, g64
    logical :: have_o, have_x, have_re, have_ed, have_k, skip

    eps = merge(2.0_c_double**(-23), 2.0_c_double**(-52), single)
    call open_table(path, unit)
    rows = 0
    do
      read (unit, '(a)', iostat=st) line
      if (st /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split_tabs(line, fld, n)
      if (n < 10) cycle
      rows = rows + 1
      call number(fld(2), re, have_re)
      call number(fld(3), ed, have_ed)
      call number(fld(5), o, have_o)
      call number(fld(7), x, have_x)
      call number(fld(8), k, have_k)
      if (.not. have_re) re = 1.0_c_double
      if (.not. have_ed) ed = 0.0_c_double
      id = method_id(trim(fld(1)))
      if (trim(fld(1)) == 'friction_factor') id = RM_FRICTION_METHOD_CLAMOND
      if (id < 0) then
        call fail('unknown function ' // trim(fld(1)))
        cycle
      end if
      f64 = -7.0_c_double
      f32 = -7.0_c_float
      g64 = -7.0_c_double
      g32 = -7.0_c_float
      if (single) then
        status = direct32(trim(fld(1)), real(re, c_float), real(ed, c_float), f32)
        status2 = friction_factor_with_f32(id, real(re, c_float), real(ed, c_float), g32)
        y = real(f32, c_double)
        dummy = real(g32, c_double)
        skip = f32 /= -7.0_c_float
      else
        status = direct64(trim(fld(1)), re, ed, f64)
        status2 = friction_factor_with(id, re, ed, g64)
        y = f64
        dummy = g64
        skip = f64 /= -7.0_c_double
      end if
      if (.not. have_o) then
        kind_of = status_kind(status)
        if (status == 0 .or. kind_of /= RM_FRICTION_NO_VALUE .or. skip) then
          call fail(trim(fld(1)) // ': expected a no-value status, row re=' // trim(fld(2)))
        end if
        if (re >= RM_FRICTION_LAMINAR_TRANSITION_PIPE .and. status2 /= status) then
          call fail(trim(fld(1)) // ': dispatcher status differs')
        end if
        cycle
      end if
      if (status /= 0) then
        call fail(trim(fld(1)) // ': status ' // status_name(status) // ' re=' // trim(fld(2)) // &
                  ' ed=' // trim(fld(3)))
        cycle
      end if
      if (re >= RM_FRICTION_LAMINAR_TRANSITION_PIPE .and. (status2 /= 0 .or. y /= dummy)) call fail(trim(fld(1)) // ': dispatcher value differs from the direct call')
      if (.not. (y > 0.0_c_double) .or. .not. ieee_is_finite(y)) then
        call fail(trim(fld(1)) // ': value is not finite and positive')
        cycle
      end if
      if (abs(y - o) > k * eps * abs(o)) then
        call fail(trim(fld(1)) // ': too far from the oracle re=' // trim(fld(2)) // ' ed=' // trim(fld(3)))
      end if
      if (have_x) then
        ref = k * eps * abs(x) + abs(x - o)
        if (abs(y - x) > ref) call fail(trim(fld(1)) // ': too far from the reference re=' // trim(fld(2)))
      end if
    end do
    close (unit)
    if (rows < 100) call fail(path // ': too few rows')
    print '(a, i0, a)', path // ': ', rows, ' rows replayed'
  end subroutine replay_friction

  integer function method_id(name)
    character(len=*), intent(in) :: name
    integer :: i
    method_id = -1
    do i = 0, method_count() - 1
      if (method_name(int(i, c_int32_t)) == name) then
        method_id = i
        return
      end if
    end do
  end function method_id

  subroutine replay_pressure(path, single)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    character(len=2048) :: line
    character(len=64) :: fld(14)
    integer :: unit, st, n, rows, status
    real(c_double) :: a(6), dp_ref, x, k, eps, y
    logical :: have(6), have_dp, have_x, have_k
    real(c_double) :: r64
    real(c_float) :: r32
    type(pipe_output) :: whole
    integer :: i

    eps = merge(2.0_c_double**(-23), 2.0_c_double**(-52), single)
    call open_table(path, unit)
    rows = 0
    do
      read (unit, '(a)', iostat=st) line
      if (st /= 0) exit
      if (line(1:1) == '#' .or. line(1:2) == 'm' // char(9)) cycle
      call split_tabs(line, fld, n)
      if (n < 13) cycle
      rows = rows + 1
      do i = 1, 6
        call number(fld(i), a(i), have(i))
      end do
      call number(fld(10), dp_ref, have_dp)
      call number(fld(12), x, have_x)
      call number(fld(13), k, have_k)
      if (single) then
        r32 = -7.0_c_float
        status = one_phase_dp_f32(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), &
                                  real(a(4), c_float), real(a(5), c_float), real(a(6), c_float), r32)
        y = real(r32, c_double)
      else
        r64 = -7.0_c_double
        status = one_phase_dp(a(1), a(2), a(3), a(4), a(5), a(6), r64)
        y = r64
        status = pipe_pressure_drop(a(1) / a(2), a(2), a(3), a(4), a(5), a(6), 1.0_c_double, whole)
        if (status /= 0) then
          call fail('whole pipe replay status')
        else
          if (abs(whole%pressure_drop - dp_ref) > k * eps * abs(dp_ref)) call fail('whole pipe pressure replay')
          if (whole%head_loss /= whole%pressure_drop / a(2)) call fail('whole pipe head loss')
          if (whole%pressure_gradient /= whole%pressure_drop / a(6)) call fail('whole pipe gradient')
          if (whole%pumping_power /= whole%pressure_drop * (a(1) / a(2))) call fail('whole pipe power')
        end if
      end if
      if (.not. have_dp) then
        if (status == 0) call fail('pressure: expected an error')
        cycle
      end if
      if (status /= 0) then
        call fail('pressure: status ' // status_name(status))
        cycle
      end if
      if (abs(y - dp_ref) > k * eps * abs(dp_ref)) call fail('pressure: too far from the oracle, row ' // &
                                                              trim(fld(1)) // ' ' // trim(fld(6)))
      if (have_x) then
        if (abs(y - x) > k * eps * abs(x) + abs(x - dp_ref)) call fail('pressure: too far from the reference')
      end if
    end do
    close (unit)
    if (rows < 10) call fail(path // ': too few rows')
    print '(a, i0, a)', path // ': ', rows, ' rows replayed'
  end subroutine replay_pressure

  ! Input that the C library rejects gives a status; the program goes on.
  subroutine check_rejections()
    real(c_double) :: f, bad(4), r64
    real(c_float) :: g
    integer :: status, i
    type(pipe_output) :: whole
    whole%pressure_drop = 5.0_c_double
    status = pipe_pressure_drop(1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double, &
                               0.0_c_double, 1.0_c_double, 0.0_c_double, whole)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. status_input(status) /= 6) call fail('bad gravity')
    if (whole%pressure_drop /= 5.0_c_double) call fail('whole pipe result changed on error')
    f = 5.0_c_double
    g = 5.0_c_float
    bad = [0.0_c_double, -1.0_c_double, ieee_value(1.0_c_double, ieee_quiet_nan), &
           ieee_value(1.0_c_double, ieee_positive_inf)]
    do i = 1, 4
      status = colebrook(bad(i), 1.0e-4_c_double, f)
      if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. f /= 5.0_c_double) then
        call fail('colebrook accepts a bad re')
      end if
      if (status_input(status) /= 0) call fail('colebrook: wrong input position')
    end do
    status = colebrook(1.0e5_c_double, -1.0e-3_c_double, f)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. status_input(status) /= 1) then
      call fail('colebrook accepts a bad ed')
    end if
    status = colebrook_f32(-1.0_c_float, 1.0e-4_c_float, g)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. g /= 5.0_c_float) call fail('f32 bad re')
    status = friction_factor_with(999_c_int32_t, 1.0e5_c_double, 1.0e-4_c_double, f)
    if (status == 0 .or. f /= 5.0_c_double) call fail('unknown method accepted')
    status = one_phase_dp(-1.0_c_double, 1000.0_c_double, 1.0e-5_c_double, 0.1_c_double, &
                          0.0_c_double, 1.0_c_double, f)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. status_input(status) /= 0) call fail('bad m')
    r64 = -7.0_c_double
    status = darcy_weisbach(1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double, r64)
    if (status /= 0 .or. abs(r64 - 0.5_c_double) > 1.0e-15_c_double) call fail('darcy_weisbach simple case')
    g = -7.0_c_float
    status = darcy_weisbach_f32(1.0_c_float, 1.0_c_float, 1.0_c_float, 1.0_c_float, 1.0_c_float, g)
    if (status /= 0 .or. abs(g - 0.5_c_float) > 1.0e-6_c_float) call fail('darcy_weisbach_f32 simple case')
    f = 5.0_c_double
    status = darcy_weisbach(1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double, 0.0_c_double, f)
    if (status == 0) call fail('zero speed must give no value')
    if (f /= 5.0_c_double) call fail('result changed on error')
  end subroutine check_rejections

  subroutine check_info()
    if (method_count() /= RM_FRICTION_METHOD_COUNT) call fail('method count')
    if (method_name(RM_FRICTION_METHOD_MOODY) /= 'moody') call fail('method name')
    if (laminar_transition_pipe() /= RM_FRICTION_LAMINAR_TRANSITION_PIPE) call fail('transition')
    if (len(version()) == 0) call fail('version')
    if (status_name(0_c_int32_t) /= 'ok') print '(a)', 'status 0 is named ' // status_name(0_c_int32_t)
  end subroutine check_info

end program replay
