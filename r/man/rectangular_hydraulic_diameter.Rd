\name{rectangular_hydraulic_diameter}
\alias{rectangular_hydraulic_diameter}
\alias{rectangular_hydraulic_diameter_f32}
\title{Hydraulic diameter of a rectangular duct}
\description{Hydraulic diameter of a rectangular duct. The _f32 form passes 32-bit numbers to the C library.}
\usage{
rectangular_hydraulic_diameter(width, height)
rectangular_hydraulic_diameter_f32(width, height)
}
\arguments{
\item{width}{width in m, greater than 0}
\item{height}{height in m, greater than 0.}
}
\value{A numeric vector as long as the inputs: the hydraulic diameter in m. An input that the library rejects stops the call with an error of class ricemath_invalid_input.}
