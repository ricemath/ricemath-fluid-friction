# Shared helpers. Copyright (c) 2026 Kevin J. Rice.

LAMINAR_TRANSITION_PIPE <- 2040

.codes <- c("1" = "ricemath_invalid_input", "2" = "ricemath_no_value", "3" = "ricemath_null_pointer",
            "4" = "ricemath_panic", "5" = "ricemath_unknown_error", "6" = "ricemath_unknown_method")

# Stop with a classed error for the first element that the library rejected.
.raise <- function(status, argnames, fname) {
  bad <- which(status != 0L)[1]
  s <- status[bad]
  info <- .Call(C_rm_status_info, s)
  kind <- info[[1]]
  pos <- info[[2]]
  cls <- if (as.character(kind) %in% names(.codes)) .codes[[as.character(kind)]] else "ricemath_unknown_error"
  what <- if (kind == 1L && pos >= 0L && pos < length(argnames)) paste0(" (input ", argnames[pos + 1L], ")") else ""
  where <- if (length(status) > 1L) paste0(" at element ", bad) else ""
  stop(structure(class = c(cls, "ricemath_error", "error", "condition"),
                 list(message = paste0(fname, ": ", info[[3]], what, where), call = NULL,
                      status = s, kind = kind,
                      input = if (kind == 1L && pos >= 0L && pos < length(argnames)) argnames[pos + 1L] else NULL)))
}

# A value that is not a plain number is invalid input, not a crash.
.numbers <- function(args, fname) {
  for (nm in names(args)) {
    a <- args[[nm]]
    if (!is.numeric(a) && !is.logical(a)) {
      stop(structure(class = c("ricemath_invalid_input", "ricemath_error", "error", "condition"),
                     list(message = paste0(fname, ": input ", nm, " must be a number"), call = NULL,
                          status = 1L, kind = 1L)))
    }
  }
  lapply(args, as.double)
}

.rm_call <- function(name, f32, ...) {
  args <- list(...)
  if (.has_uncertain(args)) return(.rm_uncertain(name, f32, args))
  r <- .Call(C_rm_call, name, f32, .numbers(args, name))
  if (any(r$status != 0L)) .raise(r$status, names(args), name)
  r$value
}

.rm_call_with <- function(method, f32, re, ed) {
  if (is.character(method) && length(method) == 1L && method %in% names(Method)) {
    method <- Method[[method]]
  }
  if (!is.numeric(method) || length(method) != 1L || is.na(method)) {
    stop(structure(class = c("ricemath_unknown_method", "ricemath_error", "error", "condition"),
                   list(message = "friction_factor_with: unknown method", call = NULL, status = 6L, kind = 6L)))
  }
  if (.has_uncertain(list(re, ed))) {
    return(.rm_uncertain("friction_factor_with", f32, list(re = re, ed = ed), method = as.integer(method)))
  }
  args <- .numbers(list(re = re, ed = ed), "friction_factor_with")
  r <- .Call(C_rm_call_with, as.integer(method), f32, args)
  if (any(r$status != 0L)) .raise(r$status, c("re", "ed"), "friction_factor_with")
  r$value
}

library_version <- function() .Call(C_rm_version)
method_count <- function() .Call(C_rm_method_count)
method_name <- function(method) .Call(C_rm_method_name, as.integer(method))
