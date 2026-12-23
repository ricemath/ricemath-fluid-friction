\name{annular_hydraulic_diameter}
\alias{annular_hydraulic_diameter}
\alias{annular_hydraulic_diameter_f32}
\title{Hydraulic diameter of a ring-shaped gap}
\description{Hydraulic diameter of a ring-shaped gap. The _f32 form passes 32-bit numbers to the C library.}
\usage{
annular_hydraulic_diameter(inner_radius, outer_radius)
annular_hydraulic_diameter_f32(inner_radius, outer_radius)
}
\arguments{
\item{inner_radius}{inner radius in m, at least 0}
\item{outer_radius}{outer radius in m, greater than inner_radius.}
}
\value{A numeric vector as long as the inputs: the hydraulic diameter in m. An input that the library rejects stops the call with an error of class ricemath_invalid_input.}
