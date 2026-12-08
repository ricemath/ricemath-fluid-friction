//go:build cgo

//nolint:revive // These thin wrappers share the documented fluidfriction API; repeated export comments would obscure the C mapping.
package frictioncgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm
#include "ricemath_fluid_friction.h"
typedef struct { double value; int32_t status; } result;
typedef void *fnptr;
static result call_re(fnptr fn, int width, double re) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float *))fn)((float)re, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double *))fn)((double)re, &out); r.value = out; } return r; }
static result call_pair(fnptr fn, int width, double re, double ed) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float, float *))fn)((float)re, (float)ed, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double, double *))fn)((double)re, (double)ed, &out); r.value = out; } return r; }
static result call_method(fnptr fn, int width, int32_t method, double re, double ed) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(int32_t, float, float, float *))fn)((int32_t)method, (float)re, (float)ed, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(int32_t, double, double, double *))fn)((int32_t)method, (double)re, (double)ed, &out); r.value = out; } return r; }
static result call_darcy(fnptr fn, int width, double fd, double l, double d, double rho, double v) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float, float, float, float, float *))fn)((float)fd, (float)l, (float)d, (float)rho, (float)v, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double, double, double, double, double *))fn)((double)fd, (double)l, (double)d, (double)rho, (double)v, &out); r.value = out; } return r; }
static result call_pressure(fnptr fn, int width, double m, double rho, double mu, double d, double roughness, double l) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float, float, float, float, float, float *))fn)((float)m, (float)rho, (float)mu, (float)d, (float)roughness, (float)l, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double, double, double, double, double, double *))fn)((double)m, (double)rho, (double)mu, (double)d, (double)roughness, (double)l, &out); r.value = out; } return r; }
*/
import "C"

import (
	"reflect"

	ff "github.com/ricemath/ricemath-fluid-friction-rust/go"
)

// width returns the byte size of the float type of x: 4 for float32, 8 for float64.
func width[T ff.Float](x T) C.int {
	return C.int(reflect.TypeOf(x).Size())
}

func unary[T ff.Float](fn C.fnptr, re T, name string) (T, error) {
	r := C.call_re(fn, width(re), C.double(re))
	return T(r.value), statusError(r.status, name)
}

func pair[T ff.Float](fn C.fnptr, re, ed T) (T, error) {
	r := C.call_pair(fn, width(re), C.double(re), C.double(ed))
	return T(r.value), statusError(r.status, "re,ed")
}

func method[T ff.Float](fn C.fnptr, m ff.Method, re, ed T) (T, error) {
	r := C.call_method(fn, width(re), C.int32_t(m), C.double(re), C.double(ed))
	return T(r.value), statusError(r.status, "method,re,ed")
}

func darcy[T ff.Float](fn C.fnptr, fd, l, d, rho, v T) (T, error) {
	r := C.call_darcy(fn, width(fd), C.double(fd), C.double(l), C.double(d), C.double(rho), C.double(v))
	return T(r.value), statusError(r.status, "fd,l,d,rho,v")
}

func pressure[T ff.Float](fn C.fnptr, m, rho, mu, d, roughness, l T) (T, error) {
	r := C.call_pressure(fn, width(m), C.double(m), C.double(rho), C.double(mu), C.double(d), C.double(roughness), C.double(l))
	return T(r.value), statusError(r.status, "m,rho,mu,d,roughness,l")
}

type (
	f64 = float64
	f32 = float32
)

func Laminar(r f64) (f64, error)         { return unary(C.fnptr(C.rm_friction_laminar), r, "re") }
func LaminarF32(r f32) (f32, error)      { return unary(C.fnptr(C.rm_friction_laminar_f32), r, "re") }
func Colebrook(r, e f64) (f64, error)    { return pair(C.fnptr(C.rm_friction_colebrook), r, e) }
func ColebrookF32(r, e f32) (f32, error) { return pair(C.fnptr(C.rm_friction_colebrook_f32), r, e) }
func Clamond(r, e f64) (f64, error)      { return pair(C.fnptr(C.rm_friction_clamond), r, e) }
func ClamondF32(r, e f32) (f32, error)   { return pair(C.fnptr(C.rm_friction_clamond_f32), r, e) }
func Blasius(r f64) (f64, error)         { return unary(C.fnptr(C.rm_friction_blasius), r, "re") }
func BlasiusF32(r f32) (f32, error)      { return unary(C.fnptr(C.rm_friction_blasius_f32), r, "re") }
func PrandtlVonKarmanNikuradse(r f64) (f64, error) {
	return unary(C.fnptr(C.rm_friction_prandtl_von_karman_nikuradse), r, "re")
}

func PrandtlVonKarmanNikuradseF32(r f32) (f32, error) {
	return unary(C.fnptr(C.rm_friction_prandtl_von_karman_nikuradse_f32), r, "re")
}
func VonKarman(e f64) (f64, error)            { return unary(C.fnptr(C.rm_friction_von_karman), e, "ed") }
func VonKarmanF32(e f32) (f32, error)         { return unary(C.fnptr(C.rm_friction_von_karman_f32), e, "ed") }
func Moody(r, e f64) (f64, error)             { return pair(C.fnptr(C.rm_friction_moody), r, e) }
func MoodyF32(r, e f32) (f32, error)          { return pair(C.fnptr(C.rm_friction_moody_f32), r, e) }
func Alshul1952(r, e f64) (f64, error)        { return pair(C.fnptr(C.rm_friction_alshul_1952), r, e) }
func Alshul1952F32(r, e f32) (f32, error)     { return pair(C.fnptr(C.rm_friction_alshul_1952_f32), r, e) }
func Wood1966(r, e f64) (f64, error)          { return pair(C.fnptr(C.rm_friction_wood_1966), r, e) }
func Wood1966F32(r, e f32) (f32, error)       { return pair(C.fnptr(C.rm_friction_wood_1966_f32), r, e) }
func Churchill1973(r, e f64) (f64, error)     { return pair(C.fnptr(C.rm_friction_churchill_1973), r, e) }
func Churchill1973F32(r, e f32) (f32, error)  { return pair(C.fnptr(C.rm_friction_churchill_1973_f32), r, e) }
func Eck1973(r, e f64) (f64, error)           { return pair(C.fnptr(C.rm_friction_eck_1973), r, e) }
func Eck1973F32(r, e f32) (f32, error)        { return pair(C.fnptr(C.rm_friction_eck_1973_f32), r, e) }
func Jain1976(r, e f64) (f64, error)          { return pair(C.fnptr(C.rm_friction_jain_1976), r, e) }
func Jain1976F32(r, e f32) (f32, error)       { return pair(C.fnptr(C.rm_friction_jain_1976_f32), r, e) }
func SwameeJain1976(r, e f64) (f64, error)    { return pair(C.fnptr(C.rm_friction_swamee_jain_1976), r, e) }
func SwameeJain1976F32(r, e f32) (f32, error) { return pair(C.fnptr(C.rm_friction_swamee_jain_1976_f32), r, e) }
func Churchill1977(r, e f64) (f64, error)     { return pair(C.fnptr(C.rm_friction_churchill_1977), r, e) }
func Churchill1977F32(r, e f32) (f32, error)  { return pair(C.fnptr(C.rm_friction_churchill_1977_f32), r, e) }
func Chen1979(r, e f64) (f64, error)          { return pair(C.fnptr(C.rm_friction_chen_1979), r, e) }
func Chen1979F32(r, e f32) (f32, error)       { return pair(C.fnptr(C.rm_friction_chen_1979_f32), r, e) }
func Round1980(r, e f64) (f64, error)         { return pair(C.fnptr(C.rm_friction_round_1980), r, e) }
func Round1980F32(r, e f32) (f32, error)      { return pair(C.fnptr(C.rm_friction_round_1980_f32), r, e) }
func Shacham1980(r, e f64) (f64, error)       { return pair(C.fnptr(C.rm_friction_shacham_1980), r, e) }
func Shacham1980F32(r, e f32) (f32, error)    { return pair(C.fnptr(C.rm_friction_shacham_1980_f32), r, e) }
func Barr1981(r, e f64) (f64, error)          { return pair(C.fnptr(C.rm_friction_barr_1981), r, e) }
func Barr1981F32(r, e f32) (f32, error)       { return pair(C.fnptr(C.rm_friction_barr_1981_f32), r, e) }
func ZigrangSylvester1(r, e f64) (f64, error) { return pair(C.fnptr(C.rm_friction_zigrang_sylvester_1), r, e) }

func ZigrangSylvester1F32(r, e f32) (f32, error) {
	return pair(C.fnptr(C.rm_friction_zigrang_sylvester_1_f32), r, e)
}

func ZigrangSylvester2(r, e f64) (f64, error) { return pair(C.fnptr(C.rm_friction_zigrang_sylvester_2), r, e) }

func ZigrangSylvester2F32(r, e f32) (f32, error) {
	return pair(C.fnptr(C.rm_friction_zigrang_sylvester_2_f32), r, e)
}
func Haaland(r, e f64) (f64, error)          { return pair(C.fnptr(C.rm_friction_haaland), r, e) }
func HaalandF32(r, e f32) (f32, error)       { return pair(C.fnptr(C.rm_friction_haaland_f32), r, e) }
func Serghides1(r, e f64) (f64, error)       { return pair(C.fnptr(C.rm_friction_serghides_1), r, e) }
func Serghides1F32(r, e f32) (f32, error)    { return pair(C.fnptr(C.rm_friction_serghides_1_f32), r, e) }
func Serghides2(r, e f64) (f64, error)       { return pair(C.fnptr(C.rm_friction_serghides_2), r, e) }
func Serghides2F32(r, e f32) (f32, error)    { return pair(C.fnptr(C.rm_friction_serghides_2_f32), r, e) }
func Tsal1989(r, e f64) (f64, error)         { return pair(C.fnptr(C.rm_friction_tsal_1989), r, e) }
func Tsal1989F32(r, e f32) (f32, error)      { return pair(C.fnptr(C.rm_friction_tsal_1989_f32), r, e) }
func Manadilli1997(r, e f64) (f64, error)    { return pair(C.fnptr(C.rm_friction_manadilli_1997), r, e) }
func Manadilli1997F32(r, e f32) (f32, error) { return pair(C.fnptr(C.rm_friction_manadilli_1997_f32), r, e) }
func Romeo2002(r, e f64) (f64, error)        { return pair(C.fnptr(C.rm_friction_romeo_2002), r, e) }
func Romeo2002F32(r, e f32) (f32, error)     { return pair(C.fnptr(C.rm_friction_romeo_2002_f32), r, e) }
func SonnadGoudar2006(r, e f64) (f64, error) { return pair(C.fnptr(C.rm_friction_sonnad_goudar_2006), r, e) }
func SonnadGoudar2006F32(r, e f32) (f32, error) {
	return pair(C.fnptr(C.rm_friction_sonnad_goudar_2006_f32), r, e)
}
func RaoKumar2007(r, e f64) (f64, error)    { return pair(C.fnptr(C.rm_friction_rao_kumar_2007), r, e) }
func RaoKumar2007F32(r, e f32) (f32, error) { return pair(C.fnptr(C.rm_friction_rao_kumar_2007_f32), r, e) }
func Buzzelli2008(r, e f64) (f64, error)    { return pair(C.fnptr(C.rm_friction_buzzelli_2008), r, e) }
func Buzzelli2008F32(r, e f32) (f32, error) { return pair(C.fnptr(C.rm_friction_buzzelli_2008_f32), r, e) }
func AvciKaragoz2009(r, e f64) (f64, error) { return pair(C.fnptr(C.rm_friction_avci_karagoz_2009), r, e) }
func AvciKaragoz2009F32(r, e f32) (f32, error) {
	return pair(C.fnptr(C.rm_friction_avci_karagoz_2009_f32), r, e)
}
func Papaevangelo2010(r, e f64) (f64, error) { return pair(C.fnptr(C.rm_friction_papaevangelo_2010), r, e) }
func Papaevangelo2010F32(r, e f32) (f32, error) {
	return pair(C.fnptr(C.rm_friction_papaevangelo_2010_f32), r, e)
}
func Brkic2011One(r, e f64) (f64, error)      { return pair(C.fnptr(C.rm_friction_brkic_2011_1), r, e) }
func Brkic2011OneF32(r, e f32) (f32, error)   { return pair(C.fnptr(C.rm_friction_brkic_2011_1_f32), r, e) }
func Brkic2011Two(r, e f64) (f64, error)      { return pair(C.fnptr(C.rm_friction_brkic_2011_2), r, e) }
func Brkic2011TwoF32(r, e f32) (f32, error)   { return pair(C.fnptr(C.rm_friction_brkic_2011_2_f32), r, e) }
func Fang2011(r, e f64) (f64, error)          { return pair(C.fnptr(C.rm_friction_fang_2011), r, e) }
func Fang2011F32(r, e f32) (f32, error)       { return pair(C.fnptr(C.rm_friction_fang_2011_f32), r, e) }
func FrictionFactor(r, e f64) (f64, error)    { return FrictionFactorWith(ff.MethodClamond, r, e) }
func FrictionFactorF32(r, e f32) (f32, error) { return FrictionFactorWithF32(ff.MethodClamond, r, e) }

func FrictionFactorWith(m ff.Method, r, e f64) (f64, error) {
	return method(C.fnptr(C.rm_friction_friction_factor_with), m, r, e)
}

func FrictionFactorWithF32(m ff.Method, r, e f32) (f32, error) {
	return method(C.fnptr(C.rm_friction_friction_factor_with_f32), m, r, e)
}

func DarcyWeisbach(fd, l, d, rho, v f64) (f64, error) {
	return darcy(C.fnptr(C.rm_friction_darcy_weisbach), fd, l, d, rho, v)
}

func DarcyWeisbachF32(fd, l, d, rho, v f32) (f32, error) {
	return darcy(C.fnptr(C.rm_friction_darcy_weisbach_f32), fd, l, d, rho, v)
}

func OnePhaseDp(m, rho, mu, d, e, l f64) (f64, error) {
	return pressure(C.fnptr(C.rm_friction_one_phase_dp), m, rho, mu, d, e, l)
}

func OnePhaseDpF32(m, rho, mu, d, e, l f32) (f32, error) {
	return pressure(C.fnptr(C.rm_friction_one_phase_dp_f32), m, rho, mu, d, e, l)
}
