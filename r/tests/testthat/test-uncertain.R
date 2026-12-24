# Scenarios of tests/features/fluidfriction_r.feature (offline S3 test doubles of class "errors").
.start <- Sys.time()

.count <- 0
meas <- function(nominal, sd, atoms = NULL) {
  if (is.null(atoms)) {
    .count <<- .count + 1
    atoms <- stats_list(.count, sd)
  }
  structure(nominal, class = "errors", errors = sqrt(sum(unlist(atoms)^2)), atoms = atoms)
}
stats_list <- function(id, sd) { l <- list(sd); names(l) <- as.character(id); l }
raw <- function(x) { v <- unclass(x); attributes(v) <- NULL; v }
atoms_of <- function(x) if (inherits(x, "errors")) attr(x, "atoms") else list()
Ops.errors <- function(e1, e2) {
  if (missing(e2)) return(meas(-raw(e1), 0, lapply(atoms_of(e1), function(a) -a)))
  a <- atoms_of(e1); b <- atoms_of(e2)
  sa <- if (.Generic == "*") (if (inherits(e1, "errors")) raw(e2) else raw(e1)) else 1
  if (.Generic == "*") {
    nominal <- raw(e1) * raw(e2)
    k <- sa
    return(meas(nominal, 0, lapply(c(a, b), function(v) v * k)))
  }
  sign <- if (.Generic == "-") -1 else 1
  nominal <- get(.Generic)(raw(e1), raw(e2))
  keys <- union(names(a), names(b))
  atoms <- lapply(keys, function(k) (if (is.null(a[[k]])) 0 else a[[k]]) + sign * (if (is.null(b[[k]])) 0 else b[[k]]))
  names(atoms) <- keys
  meas(nominal, 0, atoms)
}
registerS3method("covariance", "errors", function(x, y) {
  a <- atoms_of(x); b <- atoms_of(y)
  sum(vapply(intersect(names(a), names(b)), function(k) a[[k]] * b[[k]], 0))
}, envir = asNamespace("ricemathfluidfriction"))
sdev <- function(x) attr(x, "errors")
bits <- function(x) writeBin(as.double(raw(x)), base::raw())

reference <- function() {
  lines <- readLines("../../../tests/data/uncertain_reference.tsv")
  lines <- lines[!startsWith(lines, "#")]
  utils::read.delim(text = lines, sep = "\t", stringsAsFactors = FALSE, na.strings = character(0))
}

test_that("Plain R calls remain unchanged", {
  v <- colebrook(1e5, 1e-4)
  expect_type(v, "double")
  expect_false(is.object(v))
  expect_identical(bits(v), bits(friction_factor_with("colebrook", 1e5, 1e-4)))
  expect_error(colebrook(-1, 1e-4), class = "ricemath_invalid_input")
  expect_error(colebrook("x", 1e-4), class = "ricemath_invalid_input")
  expect_false("Imports" %in% colnames(utils::packageDescription("ricemathfluidfriction", fields = NULL)))
})

test_that("R propagates measured inputs", {
  ref <- reference()
  for (k in seq_len(nrow(ref))) {
    r <- ref[k, ]
    f <- get(r$function.)
    if (grepl("_laminar_product$", r$function.)) next
    d1 <- r$d_x1; d2 <- r$d_x2
    one <- r$x1 == "-" || r$x2 == "-"
    if (one) {
      x <- as.double(if (r$x1 == "-") r$x2 else r$x1)
      d <- as.double(if (r$x1 == "-") d2 else d1)
      s <- abs(x) * 1e-3
      res <- f(meas(x, s))
      expect_identical(bits(res), bits(f(x)))
      expect_equal(sdev(res), abs(d) * s, tolerance = 2e-5)
      expect_equal(sdev(f(meas(x, 0))), 0)
      next
    }
    x1 <- as.double(r$x1); x2 <- as.double(r$x2)
    s1 <- abs(x1) * 1e-3; s2 <- abs(x2) * 1e-3
    d1 <- as.double(d1); d2 <- as.double(d2)
    plain <- f(x1, x2)
    both <- f(meas(x1, s1), meas(x2, s2))
    cat("DBG", format(c(x1,x2,s1,s2,d1,d2,sdev(both),sdev(f(meas(x1,s1),x2)), plain), digits=6), "\n")
    expect_identical(bits(both), bits(plain))
    expect_equal(sdev(both), sqrt((d1 * s1)^2 + (d2 * s2)^2), tolerance = 2e-5)
    expect_equal(sdev(f(meas(x1, s1), x2)), abs(d1) * s1, tolerance = 2e-5)
    expect_equal(sdev(f(x1, meas(x2, s2))), abs(d2) * s2, tolerance = 2e-5)
    expect_equal(sdev(f(meas(x1, 0), meas(x2, 0))), 0)
  }
})

test_that("R preserves correlations across calls", {
  re <- meas(1e5, 1e3); ed <- meas(1e-4, 1e-6)
  same <- colebrook(re, ed) - colebrook(re, ed)
  expect_equal(sdev(same), 0, tolerance = 1e-12)
  a <- colebrook(re, 1e-4); b <- haaland(re, 1e-4)
  da <- sdev(colebrook(meas(1e5, 1e3), 1e-4)); db <- sdev(haaland(meas(1e5, 1e3), 1e-4))
  expect_equal(sdev(a - b), abs(da - db), tolerance = 1e-6)
  root <- meas(1, 1e-3)
  both <- sdev(colebrook(root * 1e5, root * 1e-4))
  h <- 1e-4
  slope <- (colebrook(1e5 * (1 + h), 1e-4 * (1 + h)) - colebrook(1e5 * (1 - h), 1e-4 * (1 - h))) / (2 * h)
  expect_equal(both, abs(slope) * 1e-3, tolerance = 1e-3)
})

test_that("R rejects invalid inputs", {
  for (bad in c(-1, NaN, Inf)) {
    m <- meas(1e5, 1)
    attr(m, "errors") <- bad
    e <- expect_error(colebrook(m, 1e-4), class = "ricemath_bad_std_dev")
    expect_match(conditionMessage(e), "std_dev")
    expect_identical(e$input, "re")
  }
  e <- expect_error(colebrook(meas(-5, 1), 1e-4), class = "ricemath_invalid_input")
  expect_identical(e$input, "re")
  e <- expect_error(colebrook(1e5, meas(NaN, 1e-6)), class = "ricemath_invalid_input")
  expect_match(conditionMessage(e), "nominal")
  expect_error(colebrook(c(1e5, 2e5), meas(1e-4, 1e-6)), class = "ricemath_type_error")
  batch <- structure(c(1e5, 2e5), class = "errors", errors = 1, atoms = list(a = 1))
  expect_error(colebrook(batch, 1e-4), class = "ricemath_type_error", regexp = "batch")
})

test_that("R reports limits and corners", {
  expect_warning(r <- colebrook(1e5, meas(1e-4, 1e-4)), class = "ricemath_near_limit")
  w <- tryCatch(colebrook(1e5, meas(1e-4, 1e-4)), warning = function(w) w)
  expect_match(conditionMessage(w), "ed")
  expect_true(is.finite(sdev(r)))
  expect_no_warning(colebrook(1e5, meas(1e-2, 1e-6)))
})

test_that("R reports jumps by output", {
  found <- FALSE
  for (ed in c(6.0e-4, 6.3e-4, 6.4e-4, 6.5e-4, 6.6e-4)) {
    e <- tryCatch(suppressWarnings(tsal_1989(1e6, meas(ed, 1e-6))), error = function(e) e)
    if (inherits(e, "ricemath_unavailable")) found <- nzchar(conditionMessage(e))
  }
  expect_true(found)
})

test_that("R change respects execution guardrails", {
  expect_lt(as.numeric(Sys.time()) - as.numeric(.start), 60)
})
