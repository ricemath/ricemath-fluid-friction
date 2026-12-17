\name{friction-re-ed}
\alias{colebrook}
\alias{colebrook_f32}
\alias{clamond}
\alias{clamond_f32}
\alias{moody}
\alias{moody_f32}
\alias{alshul_1952}
\alias{alshul_1952_f32}
\alias{wood_1966}
\alias{wood_1966_f32}
\alias{churchill_1973}
\alias{churchill_1973_f32}
\alias{eck_1973}
\alias{eck_1973_f32}
\alias{jain_1976}
\alias{jain_1976_f32}
\alias{swamee_jain_1976}
\alias{swamee_jain_1976_f32}
\alias{churchill_1977}
\alias{churchill_1977_f32}
\alias{chen_1979}
\alias{chen_1979_f32}
\alias{round_1980}
\alias{round_1980_f32}
\alias{shacham_1980}
\alias{shacham_1980_f32}
\alias{barr_1981}
\alias{barr_1981_f32}
\alias{zigrang_sylvester_1}
\alias{zigrang_sylvester_1_f32}
\alias{zigrang_sylvester_2}
\alias{zigrang_sylvester_2_f32}
\alias{haaland}
\alias{haaland_f32}
\alias{serghides_1}
\alias{serghides_1_f32}
\alias{serghides_2}
\alias{serghides_2_f32}
\alias{tsal_1989}
\alias{tsal_1989_f32}
\alias{manadilli_1997}
\alias{manadilli_1997_f32}
\alias{romeo_2002}
\alias{romeo_2002_f32}
\alias{sonnad_goudar_2006}
\alias{sonnad_goudar_2006_f32}
\alias{rao_kumar_2007}
\alias{rao_kumar_2007_f32}
\alias{buzzelli_2008}
\alias{buzzelli_2008_f32}
\alias{avci_karagoz_2009}
\alias{avci_karagoz_2009_f32}
\alias{papaevangelo_2010}
\alias{papaevangelo_2010_f32}
\alias{brkic_2011_1}
\alias{brkic_2011_1_f32}
\alias{brkic_2011_2}
\alias{brkic_2011_2_f32}
\alias{fang_2011}
\alias{fang_2011_f32}
\alias{friction_factor}
\alias{friction_factor_f32}
\title{Friction factor of the Reynolds number and the relative roughness}
\description{Friction factor of the Reynolds number and the relative roughness. The _f32 form passes 32-bit numbers to the C library.}
\usage{
colebrook(re, ed)
colebrook_f32(re, ed)
clamond(re, ed)
clamond_f32(re, ed)
moody(re, ed)
moody_f32(re, ed)
alshul_1952(re, ed)
alshul_1952_f32(re, ed)
wood_1966(re, ed)
wood_1966_f32(re, ed)
churchill_1973(re, ed)
churchill_1973_f32(re, ed)
eck_1973(re, ed)
eck_1973_f32(re, ed)
jain_1976(re, ed)
jain_1976_f32(re, ed)
swamee_jain_1976(re, ed)
swamee_jain_1976_f32(re, ed)
churchill_1977(re, ed)
churchill_1977_f32(re, ed)
chen_1979(re, ed)
chen_1979_f32(re, ed)
round_1980(re, ed)
round_1980_f32(re, ed)
shacham_1980(re, ed)
shacham_1980_f32(re, ed)
barr_1981(re, ed)
barr_1981_f32(re, ed)
zigrang_sylvester_1(re, ed)
zigrang_sylvester_1_f32(re, ed)
zigrang_sylvester_2(re, ed)
zigrang_sylvester_2_f32(re, ed)
haaland(re, ed)
haaland_f32(re, ed)
serghides_1(re, ed)
serghides_1_f32(re, ed)
serghides_2(re, ed)
serghides_2_f32(re, ed)
tsal_1989(re, ed)
tsal_1989_f32(re, ed)
manadilli_1997(re, ed)
manadilli_1997_f32(re, ed)
romeo_2002(re, ed)
romeo_2002_f32(re, ed)
sonnad_goudar_2006(re, ed)
sonnad_goudar_2006_f32(re, ed)
rao_kumar_2007(re, ed)
rao_kumar_2007_f32(re, ed)
buzzelli_2008(re, ed)
buzzelli_2008_f32(re, ed)
avci_karagoz_2009(re, ed)
avci_karagoz_2009_f32(re, ed)
papaevangelo_2010(re, ed)
papaevangelo_2010_f32(re, ed)
brkic_2011_1(re, ed)
brkic_2011_1_f32(re, ed)
brkic_2011_2(re, ed)
brkic_2011_2_f32(re, ed)
fang_2011(re, ed)
fang_2011_f32(re, ed)
friction_factor(re, ed)
friction_factor_f32(re, ed)
}
\arguments{
\item{re}{the Reynolds number (no unit)}
\item{ed}{the relative roughness (no unit)}
}
\value{A numeric vector as long as the inputs. An input that the library rejects stops the call with an error of class ricemath_invalid_input or ricemath_no_value.}
