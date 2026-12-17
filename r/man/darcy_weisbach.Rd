\name{darcy_weisbach}
\alias{darcy_weisbach}
\alias{darcy_weisbach_f32}
\title{Pressure drop from the friction factor}
\description{Pressure drop from the friction factor. The _f32 form passes 32-bit numbers to the C library.}
\usage{
darcy_weisbach(fd, l, d, rho, v)
darcy_weisbach_f32(fd, l, d, rho, v)
}
\arguments{
\item{fd}{friction factor}
\item{l}{pipe length in m}
\item{d}{inside diameter in m}
\item{rho}{density in kg/m3}
\item{v}{mean speed in m/s}
}
\value{A numeric vector as long as the inputs. An input that the library rejects stops the call with an error of class ricemath_invalid_input or ricemath_no_value.}
