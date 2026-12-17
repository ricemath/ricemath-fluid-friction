# Replay of the repository's test cases through every function of the package.
# RICEMATH_FLUID_FRICTION_FIXTURES names the folder of the case files.

dir <- Sys.getenv("RICEMATH_FLUID_FRICTION_FIXTURES")
if (!nzchar(dir)) stop("RICEMATH_FLUID_FRICTION_FIXTURES must name the folder of the case files")

read_cases <- function(file) {
  lines <- readLines(file.path(dir, file), warn = FALSE)
  lines <- lines[!startsWith(lines, "#")]
  read.delim(text = lines, colClasses = "character", na.strings = character(0), quote = "")
}

# Absolute error allowed, in units of eps * |o| (column k of the case file).
within <- function(y, o, k, eps) abs(y - o) <= k * eps * abs(o)

check_friction <- function(file, suffix, eps) {
  cases <- read_cases(file)
  expect_gt(nrow(cases), 100)
  for (i in seq_len(nrow(cases))) {
    row <- cases[i, ]
    fn <- get(paste0(row$function., suffix), envir = asNamespace("ricemathfluidfriction"))
    inputs <- if (row$function. %in% c("laminar", "blasius", "prandtl_von_karman_nikuradse")) {
      list(as.numeric(row$re))
    } else if (row$function. == "von_karman") {
      list(as.numeric(row$ed))
    } else {
      list(as.numeric(row$re), as.numeric(row$ed))
    }
    if (row$o == "-") {
      expect_error(do.call(fn, inputs), class = "ricemath_error")
    } else {
      y <- do.call(fn, inputs)
      expect_true(within(y, as.numeric(row$o), as.numeric(row$k), eps),
                  info = paste(file, i, row$function., row$re, row$ed, y, row$o))
    }
  }
}

test_that("f64 friction factors agree with the cases", {
  check_friction("friction.tsv", "", 2^-52)
})

test_that("f32 friction factors agree with the cases", {
  check_friction("friction_f32.tsv", "_f32", 2^-23)
})

check_pressure <- function(file, suffix, eps) {
  cases <- read_cases(file)
  expect_gt(nrow(cases), 100)
  dp <- get(paste0("one_phase_dp", suffix), envir = asNamespace("ricemathfluidfriction"))
  dw <- get(paste0("darcy_weisbach", suffix), envir = asNamespace("ricemathfluidfriction"))
  for (i in seq_len(nrow(cases))) {
    row <- cases[i, ]
    n <- function(x) as.numeric(row[[x]])
    if (row$dp == "-") {
      expect_error(dp(n("m"), n("rho"), n("mu"), n("d"), n("roughness"), n("l")), class = "ricemath_error")
      next
    }
    y <- dp(n("m"), n("rho"), n("mu"), n("d"), n("roughness"), n("l"))
    expect_true(within(y, n("dp"), n("k"), eps), info = paste(file, i, y, row$dp))
    # darcy_weisbach on the case's own friction factor and speed.
    z <- dw(n("fd"), n("l"), n("d"), n("rho"), n("v"))
    expect_true(within(z, n("dp"), n("k"), eps) || abs(z - n("dp")) <= 1e-3 * n("dp"),
                info = paste(file, i, z, row$dp))
  }
}

test_that("f64 pressure drops agree with the cases", {
  check_pressure("pressure.tsv", "", 2^-52)
})

test_that("f32 pressure drops agree with the cases", {
  check_pressure("pressure_f32.tsv", "_f32", 2^-23)
})
