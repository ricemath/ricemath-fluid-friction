"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.frictionFactor = frictionFactor;
exports.frictionFactorWith = frictionFactorWith;
exports.darcyWeisbach = darcyWeisbach;
exports.onePhaseDp = onePhaseDp;
exports.laminar = laminar;
exports.colebrook = colebrook;
exports.clamond = clamond;
exports.blasius = blasius;
exports.prandtlVonKarmanNikuradse = prandtlVonKarmanNikuradse;
exports.vonKarman = vonKarman;
exports.moody = moody;
exports.alshul1952 = alshul1952;
exports.wood1966 = wood1966;
exports.churchill1973 = churchill1973;
exports.eck1973 = eck1973;
exports.jain1976 = jain1976;
exports.swameeJain1976 = swameeJain1976;
exports.churchill1977 = churchill1977;
exports.chen1979 = chen1979;
exports.round1980 = round1980;
exports.shacham1980 = shacham1980;
exports.barr1981 = barr1981;
exports.zigrangSylvester1 = zigrangSylvester1;
exports.zigrangSylvester2 = zigrangSylvester2;
exports.haaland = haaland;
exports.serghides1 = serghides1;
exports.serghides2 = serghides2;
exports.tsal1989 = tsal1989;
exports.manadilli1997 = manadilli1997;
exports.romeo2002 = romeo2002;
exports.sonnadGoudar2006 = sonnadGoudar2006;
exports.raoKumar2007 = raoKumar2007;
exports.buzzelli2008 = buzzelli2008;
exports.avciKaragoz2009 = avciKaragoz2009;
exports.papaevangelo2010 = papaevangelo2010;
exports.brkic20111 = brkic20111;
exports.brkic20112 = brkic20112;
exports.fang2011 = fang2011;
var fluid_friction_js_1 = require("../../wasm/js/fluid-friction.js");
var engine_ts_1 = require("./engine.ts");
/**
 * Calculates the Darcy friction factor, using laminar flow below Re = 2040, else Clamond.
 * @customfunction FRICTION_FACTOR
 * @param re Reynolds number (dimensionless), finite and positive.
 * @param ed Relative roughness (dimensionless), finite and nonnegative.
 * @returns Darcy friction factor (dimensionless).
 */
function frictionFactor(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.friction_factor(re, ed); });
}
/**
 * Calculates the Darcy friction factor using a named method (case-insensitive).
 * @customfunction FRICTION_FACTOR_WITH
 * @param method Method name from METHODS (dimensionless text).
 * @param re Reynolds number (dimensionless), finite and positive.
 * @param ed Relative roughness (dimensionless), finite and nonnegative.
 * @returns Darcy friction factor (dimensionless).
 */
function frictionFactorWith(method, re, ed) {
    return (0, engine_ts_1.call)(function () {
        var selected = fluid_friction_js_1.METHODS.find(function (name) { return name === method.toLowerCase(); });
        if (selected === undefined)
            throw new fluid_friction_js_1.FrictionError(6, "unknown_method", "method");
        return (0, engine_ts_1.engine)().f64.friction_factor_with(selected, re, ed);
    });
}
/**
 * Calculates Darcy-Weisbach pressure drop from a Darcy factor and mean velocity.
 * @customfunction DARCY_WEISBACH
 * @param fd Darcy friction factor (dimensionless), finite and positive.
 * @param l Pipe length (m), finite and positive.
 * @param d Pipe diameter (m), finite and positive.
 * @param rho Density (kg/m³), finite and positive.
 * @param v Mean velocity (m/s), finite and nonnegative; zero gives no value.
 * @returns Pressure drop (Pa).
 */
function darcyWeisbach(fd, l, d, rho, v) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.darcy_weisbach(fd, l, d, rho, v); });
}
/**
 * Calculates single-phase pipe pressure drop using the default friction factor.
 * @customfunction ONE_PHASE_DP
 * @param m Mass flow (kg/s), finite and positive.
 * @param rho Density (kg/m³), finite and positive.
 * @param mu Dynamic viscosity (Pa s), finite and positive.
 * @param d Pipe diameter (m), finite and positive.
 * @param roughness Absolute roughness (m), finite and nonnegative.
 * @param l Pipe length (m), finite and positive.
 * @returns Pressure drop (Pa).
 */
function onePhaseDp(m, rho, mu, d, roughness, l) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.one_phase_dp(m, rho, mu, d, roughness, l); });
}
/**
 * Calculates the Darcy friction factor of laminar flow, 64 / Re.
 * @customfunction LAMINAR
 * @param re Reynolds number (-), finite and positive.
 * @returns Darcy friction factor (-).
 */
function laminar(re) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.laminar(re); });
}
/**
 * Calculates the Darcy friction factor with the Colebrook equation, solved exactly.
 * @customfunction COLEBROOK
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative below 3.7.
 * @returns Darcy friction factor (-).
 */
function colebrook(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.colebrook(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Clamond two-step solution of Colebrook.
 * @customfunction CLAMOND
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function clamond(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.clamond(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Blasius smooth-pipe correlation.
 * @customfunction BLASIUS
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @returns Darcy friction factor (-).
 */
function blasius(re) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.blasius(re); });
}
/**
 * Calculates the Darcy friction factor with the Prandtl-von Karman-Nikuradse smooth-pipe correlation.
 * @customfunction PRANDTL_VON_KARMAN_NIKURADSE
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @returns Darcy friction factor (-).
 */
function prandtlVonKarmanNikuradse(re) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.prandtl_von_karman_nikuradse(re); });
}
/**
 * Calculates the Darcy friction factor with the von Karman rough-pipe correlation.
 * @customfunction VON_KARMAN
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function vonKarman(ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.von_karman(ed); });
}
/**
 * Calculates the Darcy friction factor with the Moody correlation.
 * @customfunction MOODY
 * @param re Reynolds number (-), stated range 4000 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to below 0.01.
 * @returns Darcy friction factor (-).
 */
function moody(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.moody(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Alshul (1952) correlation.
 * @customfunction ALSHUL_1952
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function alshul1952(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.alshul_1952(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Wood (1966) correlation.
 * @customfunction WOOD_1966
 * @param re Reynolds number (-), stated range 4000 to 5e7.
 * @param ed relative roughness e/D (-), stated range 1e-5 to 0.04.
 * @returns Darcy friction factor (-).
 */
function wood1966(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.wood_1966(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Churchill (1973) correlation.
 * @customfunction CHURCHILL_1973
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function churchill1973(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.churchill_1973(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Eck (1973) correlation.
 * @customfunction ECK_1973
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function eck1973(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.eck_1973(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Jain (1976) correlation.
 * @customfunction JAIN_1976
 * @param re Reynolds number (-), stated range 5e3 to 1e7.
 * @param ed relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function jain1976(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.jain_1976(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Swamee-Jain (1976) correlation.
 * @customfunction SWAMEE_JAIN_1976
 * @param re Reynolds number (-), stated range 5e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function swameeJain1976(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.swamee_jain_1976(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Churchill (1977) correlation.
 * @customfunction CHURCHILL_1977
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function churchill1977(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.churchill_1977(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Chen (1979) correlation.
 * @customfunction CHEN_1979
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed relative roughness e/D (-), stated range 1e-7 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function chen1979(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.chen_1979(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Round (1980) correlation.
 * @customfunction ROUND_1980
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function round1980(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.round_1980(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Shacham (1980) correlation.
 * @customfunction SHACHAM_1980
 * @param re Reynolds number (-), stated range 4e3 to 4e8.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function shacham1980(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.shacham_1980(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Barr (1981) correlation.
 * @customfunction BARR_1981
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function barr1981(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.barr_1981(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the first Zigrang-Sylvester (1982) approximation.
 * @customfunction ZIGRANG_SYLVESTER_1
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function zigrangSylvester1(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.zigrang_sylvester_1(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the second Zigrang-Sylvester (1982) approximation.
 * @customfunction ZIGRANG_SYLVESTER_2
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 4e-5 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function zigrangSylvester2(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.zigrang_sylvester_2(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Haaland (1983) correlation.
 * @customfunction HAALAND
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function haaland(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.haaland(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the first Serghides correlation.
 * @customfunction SERGHIDES_1
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function serghides1(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.serghides_1(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the second Serghides correlation.
 * @customfunction SERGHIDES_2
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function serghides2(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.serghides_2(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Tsal (1989) correlation.
 * @customfunction TSAL_1989
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function tsal1989(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.tsal_1989(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Manadilli (1997) correlation.
 * @customfunction MANADILLI_1997
 * @param re Reynolds number (-), stated range 5.245e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function manadilli1997(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.manadilli_1997(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Romeo (2002) correlation.
 * @customfunction ROMEO_2002
 * @param re Reynolds number (-), stated range 3e3 to 1.5e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function romeo2002(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.romeo_2002(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Sonnad-Goudar (2006) correlation.
 * @customfunction SONNAD_GOUDAR_2006
 * @param re Reynolds number (-), stated range 4e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 1e-6 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function sonnadGoudar2006(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.sonnad_goudar_2006(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Rao-Kumar (2007) correlation.
 * @customfunction RAO_KUMAR_2007
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function raoKumar2007(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.rao_kumar_2007(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Buzzelli (2008) correlation.
 * @customfunction BUZZELLI_2008
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function buzzelli2008(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.buzzelli_2008(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Avci-Karagoz (2009) correlation.
 * @customfunction AVCI_KARAGOZ_2009
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function avciKaragoz2009(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.avci_karagoz_2009(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Papaevangelo (2010) correlation.
 * @customfunction PAPAEVANGELO_2010
 * @param re Reynolds number (-), stated range 1e4 to 1e7.
 * @param ed relative roughness e/D (-), stated range 1e-5 to 1e-3.
 * @returns Darcy friction factor (-).
 */
function papaevangelo2010(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.papaevangelo_2010(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the first Brkic (2011) correlation.
 * @customfunction BRKIC_2011_1
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function brkic20111(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.brkic_2011_1(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the second Brkic (2011) correlation.
 * @customfunction BRKIC_2011_2
 * @param re Reynolds number (-), finite and positive; no stated range.
 * @param ed relative roughness e/D (-), finite and nonnegative; no stated range.
 * @returns Darcy friction factor (-).
 */
function brkic20112(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.brkic_2011_2(re, ed); });
}
/**
 * Calculates the Darcy friction factor with the Fang (2011) correlation.
 * @customfunction FANG_2011
 * @param re Reynolds number (-), stated range 3e3 to 1e8.
 * @param ed relative roughness e/D (-), stated range 0 to 5e-2.
 * @returns Darcy friction factor (-).
 */
function fang2011(re, ed) {
    return (0, engine_ts_1.call)(function () { return (0, engine_ts_1.engine)().f64.fang_2011(re, ed); });
}
