\name{one_phase_dp}
\alias{one_phase_dp}
\alias{one_phase_dp_f32}
\title{Pressure drop of one fluid in a round pipe}
\description{Pressure drop of one fluid in a round pipe. The _f32 form passes 32-bit numbers to the C library.}
\usage{
one_phase_dp(m, rho, mu, d, roughness, l)
one_phase_dp_f32(m, rho, mu, d, roughness, l)
}
\arguments{
\item{m}{mass flow in kg/s}
\item{rho}{density in kg/m3}
\item{mu}{dynamic viscosity in Pa s}
\item{d}{inside diameter in m}
\item{roughness}{wall roughness in m}
\item{l}{pipe length in m}
}
\value{A numeric vector as long as the inputs. An input that the library rejects stops the call with an error of class ricemath_invalid_input or ricemath_no_value.}
