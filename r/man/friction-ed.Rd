\name{friction-ed}
\alias{von_karman}
\alias{von_karman_f32}
\title{Friction factor of the relative roughness}
\description{Friction factor of the relative roughness. The _f32 form passes 32-bit numbers to the C library.}
\usage{
von_karman(ed)
von_karman_f32(ed)
}
\arguments{
\item{ed}{the relative roughness (no unit)}
}
\value{A numeric vector as long as the inputs. An input that the library rejects stops the call with an error of class ricemath_invalid_input or ricemath_no_value.}
