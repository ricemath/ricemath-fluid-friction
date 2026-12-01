//go:build cgo

//nolint:revive // These thin wrappers share the documented fluidfriction API; repeated export comments would obscure the C mapping.
package frictioncgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm
#include "ricemath_fluid_friction.h"
typedef struct { double value; int32_t status; } result;
static result call_re(void *fn, int width, double re) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float *))fn)((float)re, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double *))fn)((double)re, &out); r.value = out; } return r; }
static result call_ed(void *fn, int width, double ed) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float *))fn)((float)ed, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double *))fn)((double)ed, &out); r.value = out; } return r; }
static result call_pair(void *fn, int width, double re, double ed) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float, float *))fn)((float)re, (float)ed, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double, double *))fn)((double)re, (double)ed, &out); r.value = out; } return r; }
static result call_method(void *fn, int width, int32_t method, double re, double ed) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(int32_t, float, float, float *))fn)((int32_t)method, (float)re, (float)ed, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(int32_t, double, double, double *))fn)((int32_t)method, (double)re, (double)ed, &out); r.value = out; } return r; }
static result call_darcy(void *fn, int width, double fd, double l, double d, double rho, double v) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float, float, float, float, float *))fn)((float)fd, (float)l, (float)d, (float)rho, (float)v, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double, double, double, double, double *))fn)((double)fd, (double)l, (double)d, (double)rho, (double)v, &out); r.value = out; } return r; }
static result call_pressure(void *fn, int width, double m, double rho, double mu, double d, double roughness, double l) { result r; if (width == 4) { float out = 0; r.status = ((int32_t (*)(float, float, float, float, float, float, float *))fn)((float)m, (float)rho, (float)mu, (float)d, (float)roughness, (float)l, &out); r.value = out; } else { double out = 0; r.status = ((int32_t (*)(double, double, double, double, double, double, double *))fn)((double)m, (double)rho, (double)mu, (double)d, (double)roughness, (double)l, &out); r.value = out; } return r; }
*/
import "C"

import (
	"unsafe"

	ff "github.com/ricemath/ricemath-fluid-friction-rust/go"
)

func byRe[T ff.Float](fn unsafe.Pointer, re T) (T, error) {
	r := C.call_re(fn, C.int(unsafe.Sizeof(re)), C.double(re))
	return T(r.value), statusError(r.status, "re")
}

func byEd[T ff.Float](fn unsafe.Pointer, ed T) (T, error) {
	r := C.call_ed(fn, C.int(unsafe.Sizeof(ed)), C.double(ed))
	return T(r.value), statusError(r.status, "ed")
}

func pair[T ff.Float](fn unsafe.Pointer, re, ed T) (T, error) {
	r := C.call_pair(fn, C.int(unsafe.Sizeof(re)), C.double(re), C.double(ed))
	return T(r.value), statusError(r.status, "re,ed")
}

func method[T ff.Float](fn unsafe.Pointer, m ff.Method, re, ed T) (T, error) {
	r := C.call_method(fn, C.int(unsafe.Sizeof(re)), C.int32_t(m), C.double(re), C.double(ed))
	return T(r.value), statusError(r.status, "re,ed")
}

func darcy[T ff.Float](fn unsafe.Pointer, fd, l, d, rho, v T) (T, error) {
	r := C.call_darcy(fn, C.int(unsafe.Sizeof(fd)), C.double(fd), C.double(l), C.double(d), C.double(rho), C.double(v))
	return T(r.value), statusError(r.status, "fd,l,d,rho,v")
}

func pressure[T ff.Float](fn unsafe.Pointer, m, rho, mu, d, roughness, l T) (T, error) {
	r := C.call_pressure(fn, C.int(unsafe.Sizeof(m)), C.double(m), C.double(rho), C.double(mu), C.double(d), C.double(roughness), C.double(l))
	return T(r.value), statusError(r.status, "m,rho,mu,d,roughness,l")
}
func Laminar(re float64) (float64, error)          { return byRe(C.rm_friction_laminar, re) }
func LaminarF32(re float32) (float32, error)       { return byRe(C.rm_friction_laminar_f32, re) }
func Colebrook(re, ed float64) (float64, error)    { return pair(C.rm_friction_colebrook, re, ed) }
func ColebrookF32(re, ed float32) (float32, error) { return pair(C.rm_friction_colebrook_f32, re, ed) }
func Clamond(re, ed float64) (float64, error)      { return pair(C.rm_friction_clamond, re, ed) }
func ClamondF32(re, ed float32) (float32, error)   { return pair(C.rm_friction_clamond_f32, re, ed) }
func Blasius(re float64) (float64, error)          { return byRe(C.rm_friction_blasius, re) }
func BlasiusF32(re float32) (float32, error)       { return byRe(C.rm_friction_blasius_f32, re) }
func PrandtlVonKarmanNikuradse(re float64) (float64, error) {
	return byRe(C.rm_friction_prandtl_von_karman_nikuradse, re)
}

func PrandtlVonKarmanNikuradseF32(re float32) (float32, error) {
	return byRe(C.rm_friction_prandtl_von_karman_nikuradse_f32, re)
}
func VonKarman(ed float64) (float64, error)      { return byEd(C.rm_friction_von_karman, ed) }
func VonKarmanF32(ed float32) (float32, error)   { return byEd(C.rm_friction_von_karman_f32, ed) }
func Moody(re, ed float64) (float64, error)      { return pair(C.rm_friction_moody, re, ed) }
func MoodyF32(re, ed float32) (float32, error)   { return pair(C.rm_friction_moody_f32, re, ed) }
func Alshul1952(re, ed float64) (float64, error) { return pair(C.rm_friction_alshul_1952, re, ed) }
func Alshul1952F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_alshul_1952_f32, re, ed)
}
func Wood1966(re, ed float64) (float64, error)    { return pair(C.rm_friction_wood_1966, re, ed) }
func Wood1966F32(re, ed float32) (float32, error) { return pair(C.rm_friction_wood_1966_f32, re, ed) }

func Churchill1973(re, ed float64) (float64, error) {
	return pair(C.rm_friction_churchill_1973, re, ed)
}

func Churchill1973F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_churchill_1973_f32, re, ed)
}
func Eck1973(re, ed float64) (float64, error)     { return pair(C.rm_friction_eck_1973, re, ed) }
func Eck1973F32(re, ed float32) (float32, error)  { return pair(C.rm_friction_eck_1973_f32, re, ed) }
func Jain1976(re, ed float64) (float64, error)    { return pair(C.rm_friction_jain_1976, re, ed) }
func Jain1976F32(re, ed float32) (float32, error) { return pair(C.rm_friction_jain_1976_f32, re, ed) }

func SwameeJain1976(re, ed float64) (float64, error) {
	return pair(C.rm_friction_swamee_jain_1976, re, ed)
}

func SwameeJain1976F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_swamee_jain_1976_f32, re, ed)
}

func Churchill1977(re, ed float64) (float64, error) {
	return pair(C.rm_friction_churchill_1977, re, ed)
}

func Churchill1977F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_churchill_1977_f32, re, ed)
}
func Chen1979(re, ed float64) (float64, error)     { return pair(C.rm_friction_chen_1979, re, ed) }
func Chen1979F32(re, ed float32) (float32, error)  { return pair(C.rm_friction_chen_1979_f32, re, ed) }
func Round1980(re, ed float64) (float64, error)    { return pair(C.rm_friction_round_1980, re, ed) }
func Round1980F32(re, ed float32) (float32, error) { return pair(C.rm_friction_round_1980_f32, re, ed) }

func Shacham1980(re, ed float64) (float64, error) { return pair(C.rm_friction_shacham_1980, re, ed) }

func Shacham1980F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_shacham_1980_f32, re, ed)
}
func Barr1981(re, ed float64) (float64, error)    { return pair(C.rm_friction_barr_1981, re, ed) }
func Barr1981F32(re, ed float32) (float32, error) { return pair(C.rm_friction_barr_1981_f32, re, ed) }

func ZigrangSylvester1(re, ed float64) (float64, error) {
	return pair(C.rm_friction_zigrang_sylvester_1, re, ed)
}

func ZigrangSylvester1F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_zigrang_sylvester_1_f32, re, ed)
}

func ZigrangSylvester2(re, ed float64) (float64, error) {
	return pair(C.rm_friction_zigrang_sylvester_2, re, ed)
}

func ZigrangSylvester2F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_zigrang_sylvester_2_f32, re, ed)
}
func Haaland(re, ed float64) (float64, error)    { return pair(C.rm_friction_haaland, re, ed) }
func HaalandF32(re, ed float32) (float32, error) { return pair(C.rm_friction_haaland_f32, re, ed) }
func Serghides1(re, ed float64) (float64, error) { return pair(C.rm_friction_serghides_1, re, ed) }
func Serghides1F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_serghides_1_f32, re, ed)
}
func Serghides2(re, ed float64) (float64, error) { return pair(C.rm_friction_serghides_2, re, ed) }
func Serghides2F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_serghides_2_f32, re, ed)
}
func Tsal1989(re, ed float64) (float64, error)    { return pair(C.rm_friction_tsal_1989, re, ed) }
func Tsal1989F32(re, ed float32) (float32, error) { return pair(C.rm_friction_tsal_1989_f32, re, ed) }

func Manadilli1997(re, ed float64) (float64, error) {
	return pair(C.rm_friction_manadilli_1997, re, ed)
}

func Manadilli1997F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_manadilli_1997_f32, re, ed)
}
func Romeo2002(re, ed float64) (float64, error)    { return pair(C.rm_friction_romeo_2002, re, ed) }
func Romeo2002F32(re, ed float32) (float32, error) { return pair(C.rm_friction_romeo_2002_f32, re, ed) }

func SonnadGoudar2006(re, ed float64) (float64, error) {
	return pair(C.rm_friction_sonnad_goudar_2006, re, ed)
}

func SonnadGoudar2006F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_sonnad_goudar_2006_f32, re, ed)
}

func RaoKumar2007(re, ed float64) (float64, error) { return pair(C.rm_friction_rao_kumar_2007, re, ed) }

func RaoKumar2007F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_rao_kumar_2007_f32, re, ed)
}

func Buzzelli2008(re, ed float64) (float64, error) { return pair(C.rm_friction_buzzelli_2008, re, ed) }

func Buzzelli2008F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_buzzelli_2008_f32, re, ed)
}

func AvciKaragoz2009(re, ed float64) (float64, error) {
	return pair(C.rm_friction_avci_karagoz_2009, re, ed)
}

func AvciKaragoz2009F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_avci_karagoz_2009_f32, re, ed)
}

func Papaevangelo2010(re, ed float64) (float64, error) {
	return pair(C.rm_friction_papaevangelo_2010, re, ed)
}

func Papaevangelo2010F32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_papaevangelo_2010_f32, re, ed)
}

func Brkic2011One(re, ed float64) (float64, error) { return pair(C.rm_friction_brkic_2011_1, re, ed) }

func Brkic2011OneF32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_brkic_2011_1_f32, re, ed)
}

func Brkic2011Two(re, ed float64) (float64, error) { return pair(C.rm_friction_brkic_2011_2, re, ed) }

func Brkic2011TwoF32(re, ed float32) (float32, error) {
	return pair(C.rm_friction_brkic_2011_2_f32, re, ed)
}
func Fang2011(re, ed float64) (float64, error)    { return pair(C.rm_friction_fang_2011, re, ed) }
func Fang2011F32(re, ed float32) (float32, error) { return pair(C.rm_friction_fang_2011_f32, re, ed) }

func FrictionFactor(re, ed float64) (float64, error) {
	return method(C.rm_friction_friction_factor_with, ff.Method(C.RM_FRICTION_METHOD_CLAMOND), re, ed)
}

func FrictionFactorF32(re, ed float32) (float32, error) {
	return method(C.rm_friction_friction_factor_with_f32, ff.Method(C.RM_FRICTION_METHOD_CLAMOND), re, ed)
}

func FrictionFactorWith(m ff.Method, re, ed float64) (float64, error) {
	return method(C.rm_friction_friction_factor_with, m, re, ed)
}

func FrictionFactorWithF32(m ff.Method, re, ed float32) (float32, error) {
	return method(C.rm_friction_friction_factor_with_f32, m, re, ed)
}

func DarcyWeisbach(fd, l, d, rho, v float64) (float64, error) {
	return darcy(C.rm_friction_darcy_weisbach, fd, l, d, rho, v)
}

func DarcyWeisbachF32(fd, l, d, rho, v float32) (float32, error) {
	return darcy(C.rm_friction_darcy_weisbach_f32, fd, l, d, rho, v)
}

func OnePhaseDp(m, rho, mu, d, roughness, l float64) (float64, error) {
	return pressure(C.rm_friction_one_phase_dp, m, rho, mu, d, roughness, l)
}

func OnePhaseDpF32(m, rho, mu, d, roughness, l float32) (float32, error) {
	return pressure(C.rm_friction_one_phase_dp_f32, m, rho, mu, d, roughness, l)
}
