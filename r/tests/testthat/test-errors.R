test_that("input that the library rejects gives an R error and the session goes on", {
  expect_error(laminar(-1), class = "ricemath_invalid_input")
  expect_error(laminar(NaN), class = "ricemath_invalid_input")
  expect_error(laminar(Inf), class = "ricemath_invalid_input")
  expect_error(colebrook(1e5, -0.1), class = "ricemath_invalid_input")
  expect_error(laminar("a"), class = "ricemath_invalid_input")
  expect_error(darcy_weisbach(0.02, 1, 0.1, 1000, 0), class = "ricemath_no_value")
  expect_error(one_phase_dp(-1, 1000, 1e-3, 0.1, 0, 1), class = "ricemath_invalid_input")
  expect_error(laminar(1:3 + 0, 1), regexp = "unused argument")
  expect_equal(laminar(1000), 0.064)
})

test_that("the error names the input", {
  e <- tryCatch(colebrook(1e5, -0.1), error = function(e) e)
  expect_match(conditionMessage(e), "ed")
  expect_equal(e$kind, 1L)
})

test_that("an unknown method is an error", {
  expect_error(friction_factor_with(99L, 1e5, 0.001), class = "ricemath_error")
  expect_error(friction_factor_with("nothing", 1e5, 0.001), class = "ricemath_unknown_method")
})

test_that("inputs of different lengths are an error and a vector gives a vector", {
  expect_error(colebrook(c(1e5, 2e5), c(0.1, 0.2, 0.3)))
  expect_length(colebrook(c(1e5, 2e5), 0.001), 2)
  expect_length(colebrook(numeric(0), 0.001), 0)
  expect_error(colebrook(c(1e5, -1), 0.001), regexp = "element 2")
})
