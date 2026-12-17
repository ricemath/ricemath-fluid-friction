\name{friction_factor_with}
\alias{friction_factor_with}
\alias{friction_factor_with_f32}
\title{Friction factor with a chosen method}
\description{Friction factor with a chosen method. The _f32 form passes 32-bit numbers to the C library.}
\usage{
friction_factor_with(method, re, ed)
friction_factor_with_f32(method, re, ed)
}
\arguments{
\item{method}{a method name from Method, or its number}
\item{re}{the Reynolds number (no unit)}
\item{ed}{the relative roughness (no unit)}
}
\value{A numeric vector as long as the inputs. An input that the library rejects stops the call with an error of class ricemath_invalid_input or ricemath_no_value.}
