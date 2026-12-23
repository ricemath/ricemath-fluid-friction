# Wrappers: each calls the C library through .Call. Copyright (c) 2026 Kevin J. Rice.

laminar <- function(re) .rm_call("laminar", FALSE, re = re)

laminar_f32 <- function(re) .rm_call("laminar", TRUE, re = re)

blasius <- function(re) .rm_call("blasius", FALSE, re = re)

blasius_f32 <- function(re) .rm_call("blasius", TRUE, re = re)

prandtl_von_karman_nikuradse <- function(re) .rm_call("prandtl_von_karman_nikuradse", FALSE, re = re)

prandtl_von_karman_nikuradse_f32 <- function(re) .rm_call("prandtl_von_karman_nikuradse", TRUE, re = re)

von_karman <- function(ed) .rm_call("von_karman", FALSE, ed = ed)

von_karman_f32 <- function(ed) .rm_call("von_karman", TRUE, ed = ed)

colebrook <- function(re, ed) .rm_call("colebrook", FALSE, re = re, ed = ed)

colebrook_f32 <- function(re, ed) .rm_call("colebrook", TRUE, re = re, ed = ed)

clamond <- function(re, ed) .rm_call("clamond", FALSE, re = re, ed = ed)

clamond_f32 <- function(re, ed) .rm_call("clamond", TRUE, re = re, ed = ed)

moody <- function(re, ed) .rm_call("moody", FALSE, re = re, ed = ed)

moody_f32 <- function(re, ed) .rm_call("moody", TRUE, re = re, ed = ed)

alshul_1952 <- function(re, ed) .rm_call("alshul_1952", FALSE, re = re, ed = ed)

alshul_1952_f32 <- function(re, ed) .rm_call("alshul_1952", TRUE, re = re, ed = ed)

wood_1966 <- function(re, ed) .rm_call("wood_1966", FALSE, re = re, ed = ed)

wood_1966_f32 <- function(re, ed) .rm_call("wood_1966", TRUE, re = re, ed = ed)

churchill_1973 <- function(re, ed) .rm_call("churchill_1973", FALSE, re = re, ed = ed)

churchill_1973_f32 <- function(re, ed) .rm_call("churchill_1973", TRUE, re = re, ed = ed)

eck_1973 <- function(re, ed) .rm_call("eck_1973", FALSE, re = re, ed = ed)

eck_1973_f32 <- function(re, ed) .rm_call("eck_1973", TRUE, re = re, ed = ed)

jain_1976 <- function(re, ed) .rm_call("jain_1976", FALSE, re = re, ed = ed)

jain_1976_f32 <- function(re, ed) .rm_call("jain_1976", TRUE, re = re, ed = ed)

swamee_jain_1976 <- function(re, ed) .rm_call("swamee_jain_1976", FALSE, re = re, ed = ed)

swamee_jain_1976_f32 <- function(re, ed) .rm_call("swamee_jain_1976", TRUE, re = re, ed = ed)

churchill_1977 <- function(re, ed) .rm_call("churchill_1977", FALSE, re = re, ed = ed)

churchill_1977_f32 <- function(re, ed) .rm_call("churchill_1977", TRUE, re = re, ed = ed)

chen_1979 <- function(re, ed) .rm_call("chen_1979", FALSE, re = re, ed = ed)

chen_1979_f32 <- function(re, ed) .rm_call("chen_1979", TRUE, re = re, ed = ed)

round_1980 <- function(re, ed) .rm_call("round_1980", FALSE, re = re, ed = ed)

round_1980_f32 <- function(re, ed) .rm_call("round_1980", TRUE, re = re, ed = ed)

shacham_1980 <- function(re, ed) .rm_call("shacham_1980", FALSE, re = re, ed = ed)

shacham_1980_f32 <- function(re, ed) .rm_call("shacham_1980", TRUE, re = re, ed = ed)

barr_1981 <- function(re, ed) .rm_call("barr_1981", FALSE, re = re, ed = ed)

barr_1981_f32 <- function(re, ed) .rm_call("barr_1981", TRUE, re = re, ed = ed)

zigrang_sylvester_1 <- function(re, ed) .rm_call("zigrang_sylvester_1", FALSE, re = re, ed = ed)

zigrang_sylvester_1_f32 <- function(re, ed) .rm_call("zigrang_sylvester_1", TRUE, re = re, ed = ed)

zigrang_sylvester_2 <- function(re, ed) .rm_call("zigrang_sylvester_2", FALSE, re = re, ed = ed)

zigrang_sylvester_2_f32 <- function(re, ed) .rm_call("zigrang_sylvester_2", TRUE, re = re, ed = ed)

haaland <- function(re, ed) .rm_call("haaland", FALSE, re = re, ed = ed)

haaland_f32 <- function(re, ed) .rm_call("haaland", TRUE, re = re, ed = ed)

serghides_1 <- function(re, ed) .rm_call("serghides_1", FALSE, re = re, ed = ed)

serghides_1_f32 <- function(re, ed) .rm_call("serghides_1", TRUE, re = re, ed = ed)

serghides_2 <- function(re, ed) .rm_call("serghides_2", FALSE, re = re, ed = ed)

serghides_2_f32 <- function(re, ed) .rm_call("serghides_2", TRUE, re = re, ed = ed)

tsal_1989 <- function(re, ed) .rm_call("tsal_1989", FALSE, re = re, ed = ed)

tsal_1989_f32 <- function(re, ed) .rm_call("tsal_1989", TRUE, re = re, ed = ed)

manadilli_1997 <- function(re, ed) .rm_call("manadilli_1997", FALSE, re = re, ed = ed)

manadilli_1997_f32 <- function(re, ed) .rm_call("manadilli_1997", TRUE, re = re, ed = ed)

romeo_2002 <- function(re, ed) .rm_call("romeo_2002", FALSE, re = re, ed = ed)

romeo_2002_f32 <- function(re, ed) .rm_call("romeo_2002", TRUE, re = re, ed = ed)

sonnad_goudar_2006 <- function(re, ed) .rm_call("sonnad_goudar_2006", FALSE, re = re, ed = ed)

sonnad_goudar_2006_f32 <- function(re, ed) .rm_call("sonnad_goudar_2006", TRUE, re = re, ed = ed)

rao_kumar_2007 <- function(re, ed) .rm_call("rao_kumar_2007", FALSE, re = re, ed = ed)

rao_kumar_2007_f32 <- function(re, ed) .rm_call("rao_kumar_2007", TRUE, re = re, ed = ed)

buzzelli_2008 <- function(re, ed) .rm_call("buzzelli_2008", FALSE, re = re, ed = ed)

buzzelli_2008_f32 <- function(re, ed) .rm_call("buzzelli_2008", TRUE, re = re, ed = ed)

avci_karagoz_2009 <- function(re, ed) .rm_call("avci_karagoz_2009", FALSE, re = re, ed = ed)

avci_karagoz_2009_f32 <- function(re, ed) .rm_call("avci_karagoz_2009", TRUE, re = re, ed = ed)

papaevangelo_2010 <- function(re, ed) .rm_call("papaevangelo_2010", FALSE, re = re, ed = ed)

papaevangelo_2010_f32 <- function(re, ed) .rm_call("papaevangelo_2010", TRUE, re = re, ed = ed)

brkic_2011_1 <- function(re, ed) .rm_call("brkic_2011_1", FALSE, re = re, ed = ed)

brkic_2011_1_f32 <- function(re, ed) .rm_call("brkic_2011_1", TRUE, re = re, ed = ed)

brkic_2011_2 <- function(re, ed) .rm_call("brkic_2011_2", FALSE, re = re, ed = ed)

brkic_2011_2_f32 <- function(re, ed) .rm_call("brkic_2011_2", TRUE, re = re, ed = ed)

fang_2011 <- function(re, ed) .rm_call("fang_2011", FALSE, re = re, ed = ed)

fang_2011_f32 <- function(re, ed) .rm_call("fang_2011", TRUE, re = re, ed = ed)

friction_factor <- function(re, ed) .rm_call("friction_factor", FALSE, re = re, ed = ed)

friction_factor_f32 <- function(re, ed) .rm_call("friction_factor", TRUE, re = re, ed = ed)

friction_factor_with <- function(method, re, ed) .rm_call_with(method, FALSE, re = re, ed = ed)

friction_factor_with_f32 <- function(method, re, ed) .rm_call_with(method, TRUE, re = re, ed = ed)

darcy_weisbach <- function(fd, l, d, rho, v) .rm_call("darcy_weisbach", FALSE, fd = fd, l = l, d = d, rho = rho, v = v)

darcy_weisbach_f32 <- function(fd, l, d, rho, v) .rm_call("darcy_weisbach", TRUE, fd = fd, l = l, d = d, rho = rho, v = v)

one_phase_dp <- function(m, rho, mu, d, roughness, l) .rm_call("one_phase_dp", FALSE, m = m, rho = rho, mu = mu, d = d, roughness = roughness, l = l)

one_phase_dp_f32 <- function(m, rho, mu, d, roughness, l) .rm_call("one_phase_dp", TRUE, m = m, rho = rho, mu = mu, d = d, roughness = roughness, l = l)

Method <- c(laminar = 0L, colebrook = 1L, clamond = 2L, blasius = 3L, prandtl_von_karman_nikuradse = 4L, von_karman = 5L, moody = 6L, alshul_1952 = 7L, wood_1966 = 8L, churchill_1973 = 9L, eck_1973 = 10L, jain_1976 = 11L, swamee_jain_1976 = 12L, churchill_1977 = 13L, chen_1979 = 14L, round_1980 = 15L, shacham_1980 = 16L, barr_1981 = 17L, zigrang_sylvester_1 = 18L, zigrang_sylvester_2 = 19L, haaland = 20L, serghides_1 = 21L, serghides_2 = 22L, tsal_1989 = 23L, manadilli_1997 = 24L, romeo_2002 = 25L, sonnad_goudar_2006 = 26L, rao_kumar_2007 = 27L, buzzelli_2008 = 28L, avci_karagoz_2009 = 29L, papaevangelo_2010 = 30L, brkic_2011_1 = 31L, brkic_2011_2 = 32L, fang_2011 = 33L)

rectangular_laminar_product <- function(aspect_ratio) .rm_call("rectangular_laminar_product", FALSE, aspect_ratio = aspect_ratio)

rectangular_laminar_product_f32 <- function(aspect_ratio) .rm_call("rectangular_laminar_product", TRUE, aspect_ratio = aspect_ratio)

annular_laminar_product <- function(radius_ratio) .rm_call("annular_laminar_product", FALSE, radius_ratio = radius_ratio)

annular_laminar_product_f32 <- function(radius_ratio) .rm_call("annular_laminar_product", TRUE, radius_ratio = radius_ratio)

rectangular_hydraulic_diameter <- function(width, height) .rm_call("rectangular_hydraulic_diameter", FALSE, width = width, height = height)

rectangular_hydraulic_diameter_f32 <- function(width, height) .rm_call("rectangular_hydraulic_diameter", TRUE, width = width, height = height)

annular_hydraulic_diameter <- function(inner_radius, outer_radius) .rm_call("annular_hydraulic_diameter", FALSE, inner_radius = inner_radius, outer_radius = outer_radius)

annular_hydraulic_diameter_f32 <- function(inner_radius, outer_radius) .rm_call("annular_hydraulic_diameter", TRUE, inner_radius = inner_radius, outer_radius = outer_radius)
