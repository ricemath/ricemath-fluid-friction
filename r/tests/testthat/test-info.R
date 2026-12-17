test_that("method list and library information agree with the C library", {
  expect_equal(method_count(), 34L)
  expect_length(Method, 34L)
  for (nm in names(Method)) expect_equal(method_name(Method[[nm]]), nm)
  expect_equal(LAMINAR_TRANSITION_PIPE, 2040)
  expect_match(library_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
})

test_that("the dispatcher agrees with the direct function above the laminar limit", {
  for (nm in names(Method)) {
    if (nm == "laminar" || nm == "blasius" || nm == "prandtl_von_karman_nikuradse" || nm == "von_karman") next
    direct <- get(nm)(1e5, 0.001)
    expect_equal(friction_factor_with(nm, 1e5, 0.001), direct)
    expect_equal(friction_factor_with(Method[[nm]], 1e5, 0.001), direct)
  }
  expect_equal(friction_factor(1000, 0.001), laminar(1000))
})

test_that("the example of the user page", {
  expect_equal(round(one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1), 1), 63.4)
})
