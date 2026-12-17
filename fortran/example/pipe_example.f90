program pipe_example
  use ricemath_fluid_friction
  implicit none
  integer :: status
  real(c_double) :: f, dp

  status = colebrook(1.0e5_c_double, 1.0e-4_c_double, f)
  print '(a, i0, a, f10.8)', 'colebrook status=', status, ' f=', f

  status = haaland(1.0e5_c_double, 1.0e-4_c_double, f)
  print '(a, i0, a, f10.8)', 'haaland status=', status, ' f=', f

  status = one_phase_dp(10.0_c_double, 1000.0_c_double, 1.0e-5_c_double, 0.1_c_double, &
                        0.0_c_double, 1.0_c_double, dp)
  print '(a, i0, a, f9.4, a)', 'one_phase_dp status=', status, ' dp=', dp, ' Pa'

  status = colebrook(-1.0_c_double, 1.0e-4_c_double, f)
  print '(a, i0, a, a, a, i0)', 'bad input status=', status, ' name=', status_name(status), &
    ' input=', status_input(status)
end program pipe_example
