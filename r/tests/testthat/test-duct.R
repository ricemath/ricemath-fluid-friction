# Given the reference file of the Rust test, when each row runs, then the result is inside the
# tolerance that the header of the file declares. The file is read in place.
dir <- Sys.getenv("RICEMATH_FLUID_FRICTION_FIXTURES")
if (!nzchar(dir)) stop("RICEMATH_FLUID_FRICTION_FIXTURES must name the folder of the case files")
file <- file.path(dir, "..", "data", "duct_laminar.tsv")

test_that("duct functions agree with the reference file", {
  lines <- readLines(file, warn = FALSE)
  rule <- regmatches(lines, regexec("^# O: ([0-9]+) eps relative f64; ([0-9]+) eps f32", lines))
  rule <- Filter(length, rule)[[1]]
  k64 <- as.numeric(rule[2]) * .Machine$double.eps
  k32 <- as.numeric(rule[3]) * 2^-23
  cases <- read.delim(text = lines[!startsWith(lines, "#")], colClasses = "character", quote = "")
  expect_gt(nrow(cases), 50)
  for (i in seq_len(nrow(cases))) {
    row <- cases[i, ]
    a <- as.numeric(row$a)
    b <- as.numeric(row$b)
    o <- as.numeric(row$o)
    inputs <- if (grepl("hydraulic_diameter$", row$function.)) list(a, b) else list(a)
    fn <- get(row$function., envir = asNamespace("ricemathfluidfriction"))
    expect_lte(abs(do.call(fn, inputs) - o), k64 * abs(o))
    fn32 <- get(paste0(row$function., "_f32"), envir = asNamespace("ricemathfluidfriction"))
    exact <- all(vapply(inputs, function(x) x == readBin(writeBin(x, raw(), size = 4), "numeric", size = 4), TRUE))
    if (exact) expect_lte(abs(do.call(fn32, inputs) - o), k32 * abs(o))
  }
})

test_that("invalid duct input gives an R error and the session goes on", {
  expect_error(rectangular_laminar_product(-0.1), class = "ricemath_invalid_input")
  expect_error(rectangular_laminar_product(1.5), class = "ricemath_invalid_input")
  expect_error(annular_laminar_product(1), class = "ricemath_invalid_input")
  expect_error(rectangular_hydraulic_diameter(0, 1), class = "ricemath_invalid_input")
  expect_error(annular_hydraulic_diameter(1, 0.5), class = "ricemath_invalid_input")
  expect_equal(rectangular_laminar_product(0), 96)
  expect_equal(LAMINAR_TRANSITION_PIPE, 2040)
})
