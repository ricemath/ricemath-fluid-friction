# Uncertain (S3) inputs. Copyright (c) 2026 Kevin J. Rice.
# Only the class name "errors" and its accessors are known: the nominal value is the numeric
# payload, the standard deviation is attr(x, "errors"), and an optional S3 method
# covariance(x, y) gives the covariance of two inputs. Results are built with the caller's operators.

.is_uncertain <- function(x) inherits(x, "errors")

.has_uncertain <- function(args) {
  for (a in args) if (is.object(a) && .is_uncertain(a)) return(TRUE)
  FALSE
}

.rm_condition <- function(cls, message, ..., base = "error") {
  structure(class = c(cls, "ricemath_error", base, "condition"),
            list(message = message, call = NULL, ...))
}

.rm_bad <- function(cls, fname, what, name, status) {
  stop(.rm_condition(cls, paste0(fname, ": ", what, " (input ", name, ")"), status = status,
                     kind = status, input = name))
}

.rm_type_error <- function(fname, name, what) {
  stop(.rm_condition("ricemath_type_error", paste0(fname, ": input ", name, " ", what),
                     status = 1L, kind = 1L, input = name))
}

.nominal <- function(x) {
  v <- unclass(x)
  attributes(v) <- NULL
  v
}

.read_uncertain <- function(x, name, fname) {
  if (length(x) != 1L) {
    .rm_type_error(fname, name, "is an uncertain batch array; use plain numbers or one uncertain value")
  }
  nominal <- suppressWarnings(as.double(.nominal(x)))
  sd <- attr(x, "errors")
  if (!is.numeric(sd) || length(sd) != 1L || !is.finite(sd) || sd < 0) {
    .rm_bad("ricemath_bad_std_dev", fname, "bad std_dev", name, 7L)
  }
  if (length(nominal) != 1L || is.na(nominal)) {
    .rm_bad("ricemath_invalid_input", fname, "invalid nominal", name, 1L)
  }
  list(nominal = nominal, std_dev = as.double(sd))
}

# Internal generic: a caller class registers a method covariance(x, y) when it can supply one.
covariance <- function(x, y) UseMethod("covariance")
covariance.default <- function(x, y) NULL

# Row-major correlation matrix over all inputs; NULL when nothing correlates (identity).
.correlation <- function(args, index, sds) {
  n <- length(args)
  m <- diag(1, n)
  known <- FALSE
  for (a in seq_along(index)) for (b in seq_len(a - 1L)) {
    i <- index[a]
    j <- index[b]
    if (sds[i] <= 0 || sds[j] <= 0) next
    cv <- covariance(args[[i]], args[[j]])
    if (is.null(cv)) next
    r <- as.double(cv) / (sds[i] * sds[j])
    if (is.finite(r) && r != 0) {
      m[i, j] <- r
      m[j, i] <- r
      known <- TRUE
    }
  }
  if (known) as.double(t(m)) else NULL
}

.rm_uncertain <- function(name, f32, args, method = 0L, fname = name) {
  names_ <- names(args)
  n <- length(args)
  xs <- numeric(n)
  sds <- numeric(n)
  index <- integer(0)
  for (i in seq_len(n)) {
    a <- args[[i]]
    if (.is_uncertain(a)) {
      r <- .read_uncertain(a, names_[i], fname)
      xs[i] <- r$nominal
      sds[i] <- r$std_dev
      index <- c(index, i)
    } else {
      if (!is.numeric(a) && !is.logical(a)) .rm_bad("ricemath_invalid_input", fname, "must be a number", names_[i], 1L)
      if (length(a) != 1L) .rm_type_error(fname, names_[i], "is an array; uncertain calls take single values")
      xs[i] <- as.double(a)
    }
  }
  corr <- .correlation(args, index, sds)
  r <- .Call(C_rm_propagate, name, f32, as.integer(method), xs, sds, corr)
  status <- r[[1]]
  if (status != 0L) .raise_uncertain(status, names_, fname)
  note <- r[[4]]
  pos <- bitwShiftR(note, 8L) - 1L
  par <- if (pos >= 0L && pos < n) names_[pos + 1L] else "input"
  kind <- bitwAnd(note, 255L)
  if (kind == 2L) {
    stop(.rm_condition("ricemath_unavailable",
                       paste0(fname, ": unavailable output, a jump near a formula seam (input ", par, ")"),
                       status = 9L, kind = 9L, input = par))
  }
  if (kind == 1L) {
    warning(structure(class = c("ricemath_near_limit", "ricemath_warning", "warning", "condition"),
                      list(message = paste0(fname, ": near limit: input ", par), call = NULL, input = par)))
  }
  grad <- r[[5]]
  cat('DBG2', name, kind, format(c(grad, xs, sds), digits=5), '\n')
  result <- r[[2]]
  for (i in index) result <- result + grad[i] * (args[[i]] - xs[i])
  result
}

.raise_uncertain <- function(status, names_, fname) {
  kind <- bitwAnd(status, 255L)
  if (kind == 7L) {
    pos <- bitwShiftR(status, 8L) - 1L
    nm <- if (pos >= 0L && pos < length(names_)) names_[pos + 1L] else "?"
    .rm_bad("ricemath_bad_std_dev", fname, "bad std_dev", nm, 7L)
  }
  if (kind == 8L) {
    stop(.rm_condition("ricemath_bad_correlation", paste0(fname, ": bad correlation"), status = 8L, kind = 8L))
  }
  if (kind == 9L) {
    stop(.rm_condition("ricemath_unavailable", paste0(fname, ": unavailable output"), status = 9L, kind = 9L))
  }
  .raise(status, names_, fname)
}
