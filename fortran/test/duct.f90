program duct
  ! Replays tests/data/duct_laminar.tsv through the duct functions of the binding.
  ! Tolerances are those of the table header: 64 eps (f64) and 8 eps (f32), relative.
  use ricemath_fluid_friction
  implicit none
  integer :: failures

  failures = 0
  call replay(data_path())
  call check_rejections()
  if (failures > 0) then
    print '(a, i0, a)', 'FAILED: ', failures, ' checks'
    error stop 1
  end if
  print '(a)', 'duct: all checks passed'

contains

  function data_path() result(d)
    character(len=:), allocatable :: d
    character(len=1024) :: buf
    integer :: n, st
    call get_environment_variable('RICEMATH_FIXTURES', buf, n, st)
    if (st /= 0) then
      d = '../tests/data/duct_laminar.tsv'
    else
      d = buf(1:n) // '/../data/duct_laminar.tsv'
    end if
  end function data_path

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 30) print '(a)', 'FAIL: ' // text
  end subroutine fail

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=1024) :: line
    character(len=64) :: name
    integer :: unit, st, t1, t2, t3, t4, rows, status
    real(c_double) :: a, b, o, x, r64
    real(c_float) :: r32
    logical :: exact
    open (newunit=unit, file=path, status='old', action='read', iostat=st)
    if (st /= 0) then
      print '(a)', 'cannot open ' // path
      error stop 2
    end if
    rows = 0
    do
      read (unit, '(a)', iostat=st) line
      if (st /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      t1 = index(line, char(9))
      name = line(1:t1 - 1)
      t2 = t1 + index(line(t1 + 1:), char(9))
      t3 = t2 + index(line(t2 + 1:), char(9))
      t4 = t3 + index(line(t3 + 1:), char(9))
      read (line(t1 + 1:t2 - 1), *) a
      read (line(t2 + 1:t3 - 1), *) b
      read (line(t3 + 1:t4 - 1), *) o
      read (line(t4 + 1:), *) x
      rows = rows + 1
      exact = real(real(a, c_float), c_double) == a .and. real(real(b, c_float), c_double) == b
      r64 = -7.0_c_double
      r32 = -7.0_c_float
      select case (trim(name))
      case ('rectangular_laminar_product')
        status = rectangular_laminar_product(a, r64)
        if (exact) status = status + rectangular_laminar_product_f32(real(a, c_float), r32)
      case ('annular_laminar_product')
        status = annular_laminar_product(a, r64)
        if (exact) status = status + annular_laminar_product_f32(real(a, c_float), r32)
      case ('rectangular_hydraulic_diameter')
        status = rectangular_hydraulic_diameter(a, b, r64)
        if (exact) status = status + rectangular_hydraulic_diameter_f32(real(a, c_float), real(b, c_float), r32)
      case ('annular_hydraulic_diameter')
        status = annular_hydraulic_diameter(a, b, r64)
        if (exact) status = status + annular_hydraulic_diameter_f32(real(a, c_float), real(b, c_float), r32)
      case default
        call fail('unknown function ' // trim(name))
        cycle
      end select
      if (status /= 0) call fail(trim(name) // ' gave a status')
      if (abs(r64 - o) > 64.0_c_double * epsilon(1.0_c_double) * abs(o)) call fail(trim(name) // ' f64')
      if (exact) then
        if (abs(real(r32, c_double) - o) > 8.0_c_double * real(epsilon(1.0_c_float), c_double) * abs(o)) &
          call fail(trim(name) // ' f32')
      end if
      if (abs(x - o) > 1.0e-7_c_double * abs(o)) call fail(trim(name) // ' cross-check')
    end do
    close (unit)
    if (rows < 50) call fail('too few rows')
  end subroutine replay

  subroutine check_rejections()
    real(c_double) :: r
    real(c_float) :: g
    integer :: status
    r = 5.0_c_double
    status = rectangular_laminar_product(2.0_c_double, r)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. r /= 5.0_c_double) call fail('rect product bad')
    status = annular_laminar_product(-0.5_c_double, r)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. r /= 5.0_c_double) call fail('annular product bad')
    status = rectangular_hydraulic_diameter(-1.0_c_double, 1.0_c_double, r)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. r /= 5.0_c_double) call fail('rect diameter bad')
    status = annular_hydraulic_diameter(2.0_c_double, 1.0_c_double, r)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. r /= 5.0_c_double) call fail('annular diameter bad')
    g = 5.0_c_float
    status = rectangular_laminar_product_f32(2.0_c_float, g)
    if (status_kind(status) /= RM_FRICTION_INVALID_INPUT .or. g /= 5.0_c_float) call fail('f32 bad')
  end subroutine check_rejections

end program duct
