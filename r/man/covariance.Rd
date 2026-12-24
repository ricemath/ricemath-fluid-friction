\name{covariance}
\alias{covariance}
\alias{covariance.default}
\title{Covariance hook for uncertain inputs}
\description{An uncertain input is an S3 object of class "errors": its numeric payload is the nominal value and attr(x, "errors") is the standard deviation. A caller class may define a covariance(x, y) method; the package then passes the correlations to the C library. Without a method the inputs are independent. Results are built with the operators of the caller's class. Uncertain batch arrays raise the condition class ricemath_type_error.}
\usage{
covariance(x, y)
}
\arguments{\item{x}{an uncertain input.}\item{y}{another uncertain input.}}
\value{The covariance as a number, or NULL when it is not known.}
