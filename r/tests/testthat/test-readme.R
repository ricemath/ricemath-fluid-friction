# Runs the R examples of r/README.md in order, in one new environment.
# The installation commands are shell blocks, so only the r blocks run.
# A block marked "# skip" is left out.

readme_path <- test_path("..", "..", "README.md")

test_that("the R page exists", {
  expect_true(file.exists(readme_path))
})

test_that("the examples of the R page run in order", {
  skip_if_not(file.exists(readme_path), "R page missing")
  lines <- readLines(readme_path, encoding = "UTF-8")
  starts <- which(lines == "```r")
  ends <- vapply(starts, function(s) {
    e <- which(lines[(s + 1):length(lines)] == "```")
    s + e[1]
  }, integer(1))
  expect_gt(length(starts), 0L)
  blocks <- Map(function(s, e) lines[(s + 1):(e - 1)], starts, ends)
  blocks <- Filter(function(b) !any(grepl("# skip", b, fixed = TRUE)), blocks)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    code <- paste(blocks[[i]], collapse = "\n")
    eval(parse(text = code), envir = env)
  }
  expect_true(exists("fd", envir = env, inherits = FALSE))
  expect_true(exists("dp", envir = env, inherits = FALSE))
})
