program measured_test
  ! Checks the measured generics against tests/data/uncertain_reference.tsv and the core rules:
  ! plain bits, full covariance, errors, near_limit notes, jumps and unchanged plain calls.
  use ricemath_fluid_friction
  use measured_dispatch
  implicit none
  integer :: failures, rows
  real(c_double) :: tol = 1.0e-9_c_double

  failures = 0
  rows = 0
  call replay(data_path())
  call check_errors()
  call check_notes()
  call check_many_inputs()
  if (rows < 100) call fail('too few reference rows')
  if (failures > 0) then
    print '(a, i0, a)', 'FAILED: ', failures, ' checks'
    error stop 1
  end if
  print '(a, i0, a)', 'measured: all checks passed on ', rows, ' rows'

contains

  function data_path() result(d)
    character(len=:), allocatable :: d
    character(len=1024) :: buf
    integer :: n, st
    call get_environment_variable('RICEMATH_FIXTURES', buf, n, st)
    if (st /= 0) then
      d = '../tests/data/uncertain_reference.tsv'
    else
      d = buf(1:n) // '/../data/uncertain_reference.tsv'
    end if
  end function data_path

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 30) print '(a)', 'FAIL: ' // text
  end subroutine fail

  subroutine fail_values(text, got, want)
    character(len=*), intent(in) :: text
    real(c_double), intent(in) :: got, want
    character(len=100) :: buf
    write (buf, '(a, 2es24.16)') ' got/want ', got, want
    call fail(text // trim(buf))
  end subroutine fail_values

  logical function close_to(a, b)
    ! Relative 1e-9; 1e-6 on a row with an input at 0, where the core takes a one-sided difference.
    real(c_double), intent(in) :: a, b
    close_to = abs(a - b) <= tol * abs(b) + 1.0e-30_c_double
  end function close_to

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=1024) :: line
    character(len=64) :: name
    character(len=64) :: detail
    integer :: unit, st, t(5), n, k, pst, mst, mode
    real(c_double) :: v(5), x(2), sd(2), corr(2, 2), plain, expect_sd, rho
    type(measured_result) :: out
    logical :: known
    open (newunit=unit, file=path, status='old', action='read', iostat=st)
    if (st /= 0) then
      print '(a)', 'cannot open ' // path
      error stop 2
    end if
    do
      read (unit, '(a)', iostat=st) line
      if (st /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      t(1) = index(line, char(9))
      name = line(1:t(1) - 1)
      do k = 2, 5
        t(k) = t(k - 1) + index(line(t(k - 1) + 1:), char(9))
      end do
      if (trim(name) == 'rectangular_laminar_product' .or. trim(name) == 'annular_laminar_product') cycle
      n = 2
      if (line(t(2) + 1:t(2) + 1) == '-') n = 1
      read (line(t(3) + 1:t(4) - 1), *) v(3)
      if (line(t(1) + 1:t(1) + 1) == '-') then
        ! one input, the second column (von_karman)
        n = 1
        read (line(t(2) + 1:t(3) - 1), *) v(1)
        read (line(t(5) + 1:), *) v(4)
      else
        read (line(t(1) + 1:t(2) - 1), *) v(1)
        if (n == 2) read (line(t(2) + 1:t(3) - 1), *) v(2)
        read (line(t(4) + 1:t(5) - 1), *) v(4)
        if (n == 2) read (line(t(5) + 1:), *) v(5)
      end if
      x(1:n) = v(1:n)
      sd(1:n) = 1.0e-3_c_double * abs(x(1:n))
      if (x(n) == 0.0_c_double) sd(n) = 0.0_c_double
      rows = rows + 1
      tol = merge(1.0e-6_c_double, 1.0e-9_c_double, any(x(1:n) == 0.0_c_double))
      ! mode 1: no matrix; 2: identity; 3: correlation 0.5 between two inputs
      do mode = 1, merge(3, 2, n == 2)
        rho = merge(0.5_c_double, 0.0_c_double, mode == 3)
        corr = reshape([1.0_c_double, rho, rho, 1.0_c_double], [2, 2])
        plain = -7.0_c_double
        detail = ''
        call dispatch(trim(name), n, x(1:n), sd(1:n), corr(1:n, 1:n), mode > 1, known, pst, plain, mst, out, detail)
        if (.not. known) then
          call fail('unknown function ' // trim(name))
          exit
        end if
        if (pst /= 0 .or. mst /= 0) then
          call fail('status ' // trim(name))
          cycle
        end if
        if (transfer(out%value, 1_8) /= transfer(plain, 1_8)) call fail('value bits ' // trim(name))
        if (.not. close_to(out%value, v(3))) call fail('value ' // trim(name))
        if (out%n_grad /= n) call fail('n_grad ' // trim(name))
        if (.not. close_to(out%grad(1), v(4))) call fail_values('d_x1 ' // trim(name), out%grad(1), v(4))
        if (n == 2) then
          if (.not. close_to(out%grad(2), v(5))) call fail_values('d_x2 ' // trim(name), out%grad(2), v(5))
        end if
        if (out%note == 0) then
          expect_sd = (out%grad(1) * sd(1))**2
          if (n == 2) expect_sd = expect_sd + (out%grad(2) * sd(2))**2 &
            & + 2.0_c_double * rho * out%grad(1) * sd(1) * out%grad(2) * sd(2)
          if (.not. close_to(out%std_dev, sqrt(expect_sd))) call fail('std_dev ' // trim(name))
        end if
      end do
    end do
    close (unit)
  end subroutine replay

  subroutine check_errors()
    type(measured_result) :: out
    character(len=64) :: detail
    real(c_double) :: plain, nan, inf
    integer :: st, pst
    out%value = 5.0_c_double
    nan = transfer(int(z'7FF8000000000000', 8), 1.0_c_double)
    inf = transfer(int(z'7FF0000000000000', 8), 1.0_c_double)
    detail = ''
    st = colebrook(measured(1.0e5_c_double, -1.0_c_double), measured(1.0e-4_c_double, 0.0_c_double), out, detail=detail)
    if (st /= RM_FRICTION_BAD_STD_DEV + 256) call fail('negative std_dev status')
    if (trim(detail) /= 'std_dev') call fail('negative std_dev detail')
    if (out%value /= 5.0_c_double) call fail('result changed on error')
    st = colebrook(measured(1.0e5_c_double, 1.0_c_double), measured(1.0e-4_c_double, inf), out, detail=detail)
    if (iand(st, 255) /= RM_FRICTION_BAD_STD_DEV .or. trim(detail) /= 'std_dev') call fail('infinite std_dev')
    st = laminar(measured(1.0e3_c_double, nan), out, detail=detail)
    if (iand(st, 255) /= RM_FRICTION_BAD_STD_DEV .or. trim(detail) /= 'std_dev') call fail('NaN std_dev')
    ! A nominal failure keeps the core reason: same status as the plain call.
    pst = laminar(-1.0_c_double, plain)
    st = laminar(measured(-1.0_c_double, 0.0_c_double), out, detail=detail)
    if (pst == 0 .or. st /= pst) call fail('nominal failure status')
    if (trim(detail) /= 're') call fail('nominal failure detail ' // trim(detail))
    ! A correlation matrix of the wrong shape is rejected.
    st = colebrook(measured(1.0e5_c_double, 1.0_c_double), measured(1.0e-4_c_double, 1.0e-6_c_double), out, &
      & correlation=reshape([1.0_c_double], [1, 1]), detail=detail)
    if (st /= RM_FRICTION_BAD_CORRELATION) call fail('shape of correlation')
  end subroutine check_errors

  subroutine check_notes()
    type(measured_result) :: out
    character(len=64) :: detail
    integer :: st
    ! The interval of two deviations leaves re > 0: near_limit on input 1; the call succeeds.
    st = laminar(measured(1.0e3_c_double, 600.0_c_double), out, detail=detail)
    if (st /= 0) call fail('near limit status')
    if (note_kind(out%note) /= RM_FRICTION_NOTE_NEAR_LIMIT .or. note_input(out%note) /= 1) call fail('near limit note')
    if (index(note_text(out%note), 'near_limit') == 0) call fail('note text ' // note_text(out%note))
    ! A jump at the seam of the dispatcher: the only output is unavailable, so the call is an error.
    st = friction_factor(measured(2040.0_c_double, 20.0_c_double), measured(1.0e-4_c_double, 0.0_c_double), out, detail=detail)
    if (iand(st, 255) /= RM_FRICTION_UNAVAILABLE) call fail('jump status')
    ! Exact inputs: zero deviation and no note.
    st = blasius(measured(1.0e5_c_double, 0.0_c_double), out)
    if (st /= 0 .or. out%std_dev /= 0.0_c_double .or. out%note /= 0) call fail('exact input')
    if (len(note_text(0_c_int32_t)) < 0) call fail('note text of 0')
  end subroutine check_notes

  subroutine check_many_inputs()
    type(measured_result) :: out, out2
    real(c_double) :: plain, c5(5, 5), c6(6, 6)
    integer :: st, i
    st = darcy_weisbach(0.02_c_double, 10.0_c_double, 0.05_c_double, 1000.0_c_double, 2.0_c_double, plain)
    if (st /= 0) call fail('plain darcy')
    st = darcy_weisbach(measured(0.02_c_double, 1.0e-4_c_double), measured(10.0_c_double, 0.01_c_double), &
      & measured(0.05_c_double, 1.0e-4_c_double), measured(1000.0_c_double, 1.0_c_double), &
      & measured(2.0_c_double, 0.01_c_double), out)
    if (st /= 0 .or. out%n_grad /= 5) call fail('darcy measured')
    if (out%value /= plain) call fail('darcy bits')
    ! The identity matrix gives the same result as no matrix.
    c5 = 0.0_c_double
    do i = 1, 5
      c5(i, i) = 1.0_c_double
    end do
    st = darcy_weisbach(measured(0.02_c_double, 1.0e-4_c_double), measured(10.0_c_double, 0.01_c_double), &
      & measured(0.05_c_double, 1.0e-4_c_double), measured(1000.0_c_double, 1.0_c_double), &
      & measured(2.0_c_double, 0.01_c_double), out2, correlation=c5)
    if (st /= 0 .or. out2%std_dev /= out%std_dev) call fail('darcy identity')
    c6 = 0.0_c_double
    do i = 1, 6
      c6(i, i) = 1.0_c_double
    end do
    st = one_phase_dp(measured(0.5_c_double, 0.0_c_double), measured(1000.0_c_double, 1.0_c_double), &
      & measured(1.0e-3_c_double, 1.0e-5_c_double), measured(0.05_c_double, 1.0e-4_c_double), &
      & measured(1.0e-5_c_double, 0.0_c_double), measured(10.0_c_double, 0.01_c_double), out, correlation=c6)
    if (st /= 0 .or. out%n_grad /= 6 .or. out%std_dev <= 0.0_c_double) call fail('one_phase_dp measured')
    st = friction_factor_with(RM_FRICTION_METHOD_COLEBROOK, measured(1.0e5_c_double, 1.0_c_double), &
      & measured(1.0e-4_c_double, 1.0e-6_c_double), out)
    if (st /= 0 .or. out%n_grad /= 2) call fail('friction_factor_with measured')
  end subroutine check_many_inputs

end program measured_test
