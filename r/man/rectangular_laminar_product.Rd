\name{rectangular_laminar_product}
\alias{rectangular_laminar_product}
\alias{rectangular_laminar_product_f32}
\title{Friction factor times Reynolds number, rectangular duct}
\description{Friction factor times Reynolds number, rectangular duct. The _f32 form passes 32-bit numbers to the C library.}
\usage{
rectangular_laminar_product(aspect_ratio)
rectangular_laminar_product_f32(aspect_ratio)
}
\arguments{
\item{aspect_ratio}{short side divided by long side, from 0 to 1 (0 is parallel plates, result 96). No unit.}
}
\value{A numeric vector as long as the inputs: the product of the Darcy friction factor and the Reynolds number in slow flow, no unit. An input that the library rejects stops the call with an error of class ricemath_invalid_input.}
