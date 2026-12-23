\name{annular_laminar_product}
\alias{annular_laminar_product}
\alias{annular_laminar_product_f32}
\title{Friction factor times Reynolds number, ring-shaped gap}
\description{Friction factor times Reynolds number, ring-shaped gap. The _f32 form passes 32-bit numbers to the C library.}
\usage{
annular_laminar_product(radius_ratio)
annular_laminar_product_f32(radius_ratio)
}
\arguments{
\item{radius_ratio}{inner radius divided by outer radius, at least 0 and less than 1 (0 is a round pipe, result 64). No unit.}
}
\value{A numeric vector as long as the inputs: the product of the Darcy friction factor and the Reynolds number in slow flow, no unit. An input that the library rejects stops the call with an error of class ricemath_invalid_input.}
