\name{friction-re}
\alias{laminar}
\alias{laminar_f32}
\alias{blasius}
\alias{blasius_f32}
\alias{prandtl_von_karman_nikuradse}
\alias{prandtl_von_karman_nikuradse_f32}
\title{Friction factor of the Reynolds number}
\description{Friction factor of the Reynolds number. The _f32 form passes 32-bit numbers to the C library.}
\usage{
laminar(re)
laminar_f32(re)
blasius(re)
blasius_f32(re)
prandtl_von_karman_nikuradse(re)
prandtl_von_karman_nikuradse_f32(re)
}
\arguments{
\item{re}{the Reynolds number (no unit)}
}
\value{A numeric vector as long as the inputs. An input that the library rejects stops the call with an error of class ricemath_invalid_input or ricemath_no_value.}
