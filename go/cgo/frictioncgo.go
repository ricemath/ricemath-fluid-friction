//go:build cgo

package frictioncgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm
#include "ricemath_fluid_friction.h"
static int32_t call_re(int32_t (*fn)(double, double *), double re, double *out) { return fn(re, out); }
static int32_t call_ed(int32_t (*fn)(double, double *), double ed, double *out) { return fn(ed, out); }
static int32_t call_pair(int32_t (*fn)(double, double, double *), double re, double ed, double *out) { return fn(re, ed, out); }
static int32_t call_method(int32_t (*fn)(int32_t, double, double, double *), int32_t method, double re, double ed, double *out) { return fn(method, re, ed, out); }
static int32_t call_darcy(int32_t (*fn)(double, double, double, double, double, double *), double fd, double l, double d, double rho, double v, double *out) { return fn(fd, l, d, rho, v, out); }
static int32_t call_pressure(int32_t (*fn)(double, double, double, double, double, double, double *), double m, double rho, double mu, double d, double roughness, double l, double *out) { return fn(m, rho, mu, d, roughness, l, out); }
static int32_t call_re32(int32_t (*fn)(float, float *), float re, float *out) { return fn(re, out); }
static int32_t call_ed32(int32_t (*fn)(float, float *), float ed, float *out) { return fn(ed, out); }
static int32_t call_pair32(int32_t (*fn)(float, float, float *), float re, float ed, float *out) { return fn(re, ed, out); }
static int32_t call_method32(int32_t (*fn)(int32_t, float, float, float *), int32_t method, float re, float ed, float *out) { return fn(method, re, ed, out); }
static int32_t call_darcy32(int32_t (*fn)(float, float, float, float, float, float *), float fd, float l, float d, float rho, float v, float *out) { return fn(fd, l, d, rho, v, out); }
static int32_t call_pressure32(int32_t (*fn)(float, float, float, float, float, float, float *), float m, float rho, float mu, float d, float roughness, float l, float *out) { return fn(m, rho, mu, d, roughness, l, out); }
*/
import "C"

import (
	"unsafe"

	ff "github.com/ricemath/ricemath-fluid-friction-rust/go"
)

func unaryRe(fn unsafe.Pointer, re float64) (float64, error) {
	var out C.double
	status := C.call_re((*[0]byte)(fn), C.double(re), &out)
	return float64(out), statusError(status, "re")
}

func unaryEd(fn unsafe.Pointer, ed float64) (float64, error) {
	var out C.double
	status := C.call_ed((*[0]byte)(fn), C.double(ed), &out)
	return float64(out), statusError(status, "ed")
}

func pair(fn unsafe.Pointer, re, ed float64) (float64, error) {
	var out C.double
	status := C.call_pair((*[0]byte)(fn), C.double(re), C.double(ed), &out)
	return float64(out), statusError(status, "re,ed")
}

func method(fn unsafe.Pointer, method ff.Method, re, ed float64) (float64, error) {
	var out C.double
	status := C.call_method((*[0]byte)(fn), C.int32_t(method), C.double(re), C.double(ed), &out)
	return float64(out), statusError(status, "re,ed")
}

func darcy(fn unsafe.Pointer, fd, l, d, rho, v float64) (float64, error) {
	var out C.double
	status := C.call_darcy((*[0]byte)(fn), C.double(fd), C.double(l), C.double(d), C.double(rho), C.double(v), &out)
	return float64(out), statusError(status, "fd,l,d,rho,v")
}

func pressure(fn unsafe.Pointer, m, rho, mu, d, roughness, l float64) (float64, error) {
	var out C.double
	status := C.call_pressure((*[0]byte)(fn), C.double(m), C.double(rho), C.double(mu), C.double(d), C.double(roughness), C.double(l), &out)
	return float64(out), statusError(status, "m,rho,mu,d,roughness,l")
}

func unaryRe32(fn unsafe.Pointer, re float32) (float32, error) {
	var out C.float
	status := C.call_re32((*[0]byte)(fn), C.float(re), &out)
	return float32(out), statusError(status, "re")
}

func unaryEd32(fn unsafe.Pointer, ed float32) (float32, error) {
	var out C.float
	status := C.call_ed32((*[0]byte)(fn), C.float(ed), &out)
	return float32(out), statusError(status, "ed")
}

func pair32(fn unsafe.Pointer, re, ed float32) (float32, error) {
	var out C.float
	status := C.call_pair32((*[0]byte)(fn), C.float(re), C.float(ed), &out)
	return float32(out), statusError(status, "re,ed")
}

func method32(fn unsafe.Pointer, method ff.Method, re, ed float32) (float32, error) {
	var out C.float
	status := C.call_method32((*[0]byte)(fn), C.int32_t(method), C.float(re), C.float(ed), &out)
	return float32(out), statusError(status, "re,ed")
}

func darcy32(fn unsafe.Pointer, fd, l, d, rho, v float32) (float32, error) {
	var out C.float
	status := C.call_darcy32((*[0]byte)(fn), C.float(fd), C.float(l), C.float(d), C.float(rho), C.float(v), &out)
	return float32(out), statusError(status, "fd,l,d,rho,v")
}

func pressure32(fn unsafe.Pointer, m, rho, mu, d, roughness, l float32) (float32, error) {
	var out C.float
	status := C.call_pressure32((*[0]byte)(fn), C.float(m), C.float(rho), C.float(mu), C.float(d), C.float(roughness), C.float(l), &out)
	return float32(out), statusError(status, "m,rho,mu,d,roughness,l")
}

func Laminar(re float64) (float64, error) { return unaryRe(C.rm_friction_laminar, re) }

func LaminarF32(re float32) (float32, error) { return unaryRe32(C.rm_friction_laminar_f32, re) }

func Colebrook(re, ed float64) (float64, error) { return pair(C.rm_friction_colebrook, re, ed) }

func ColebrookF32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_colebrook_f32, re, ed)
}

func Clamond(re, ed float64) (float64, error) { return pair(C.rm_friction_clamond, re, ed) }

func ClamondF32(re, ed float32) (float32, error) { return pair32(C.rm_friction_clamond_f32, re, ed) }

func Blasius(re float64) (float64, error) { return unaryRe(C.rm_friction_blasius, re) }

func BlasiusF32(re float32) (float32, error) { return unaryRe32(C.rm_friction_blasius_f32, re) }

func PrandtlVonKarmanNikuradse(re float64) (float64, error) {
	return unaryRe(C.rm_friction_prandtl_von_karman_nikuradse, re)
}

func PrandtlVonKarmanNikuradseF32(re float32) (float32, error) {
	return unaryRe32(C.rm_friction_prandtl_von_karman_nikuradse_f32, re)
}

func VonKarman(ed float64) (float64, error) { return unaryEd(C.rm_friction_von_karman, ed) }

func VonKarmanF32(ed float32) (float32, error) { return unaryEd32(C.rm_friction_von_karman_f32, ed) }

func Moody(re, ed float64) (float64, error) { return pair(C.rm_friction_moody, re, ed) }

func MoodyF32(re, ed float32) (float32, error) { return pair32(C.rm_friction_moody_f32, re, ed) }

func Alshul1952(re, ed float64) (float64, error) { return pair(C.rm_friction_alshul_1952, re, ed) }

func Alshul1952F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_alshul_1952_f32, re, ed)
}

func Wood1966(re, ed float64) (float64, error) { return pair(C.rm_friction_wood_1966, re, ed) }

func Wood1966F32(re, ed float32) (float32, error) { return pair32(C.rm_friction_wood_1966_f32, re, ed) }

func Churchill1973(re, ed float64) (float64, error) {
	return pair(C.rm_friction_churchill_1973, re, ed)
}

func Churchill1973F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_churchill_1973_f32, re, ed)
}

func Eck1973(re, ed float64) (float64, error) { return pair(C.rm_friction_eck_1973, re, ed) }

func Eck1973F32(re, ed float32) (float32, error) { return pair32(C.rm_friction_eck_1973_f32, re, ed) }

func Jain1976(re, ed float64) (float64, error) { return pair(C.rm_friction_jain_1976, re, ed) }

func Jain1976F32(re, ed float32) (float32, error) { return pair32(C.rm_friction_jain_1976_f32, re, ed) }

func SwameeJain1976(re, ed float64) (float64, error) {
	return pair(C.rm_friction_swamee_jain_1976, re, ed)
}

func SwameeJain1976F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_swamee_jain_1976_f32, re, ed)
}

func Churchill1977(re, ed float64) (float64, error) {
	return pair(C.rm_friction_churchill_1977, re, ed)
}

func Churchill1977F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_churchill_1977_f32, re, ed)
}

func Chen1979(re, ed float64) (float64, error) { return pair(C.rm_friction_chen_1979, re, ed) }

func Chen1979F32(re, ed float32) (float32, error) { return pair32(C.rm_friction_chen_1979_f32, re, ed) }

func Round1980(re, ed float64) (float64, error) { return pair(C.rm_friction_round_1980, re, ed) }

func Round1980F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_round_1980_f32, re, ed)
}

func Shacham1980(re, ed float64) (float64, error) { return pair(C.rm_friction_shacham_1980, re, ed) }

func Shacham1980F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_shacham_1980_f32, re, ed)
}

func Barr1981(re, ed float64) (float64, error) { return pair(C.rm_friction_barr_1981, re, ed) }

func Barr1981F32(re, ed float32) (float32, error) { return pair32(C.rm_friction_barr_1981_f32, re, ed) }

func ZigrangSylvester1(re, ed float64) (float64, error) {
	return pair(C.rm_friction_zigrang_sylvester_1, re, ed)
}

func ZigrangSylvester1F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_zigrang_sylvester_1_f32, re, ed)
}

func ZigrangSylvester2(re, ed float64) (float64, error) {
	return pair(C.rm_friction_zigrang_sylvester_2, re, ed)
}

func ZigrangSylvester2F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_zigrang_sylvester_2_f32, re, ed)
}

func Haaland(re, ed float64) (float64, error) { return pair(C.rm_friction_haaland, re, ed) }

func HaalandF32(re, ed float32) (float32, error) { return pair32(C.rm_friction_haaland_f32, re, ed) }

func Serghides1(re, ed float64) (float64, error) { return pair(C.rm_friction_serghides_1, re, ed) }

func Serghides1F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_serghides_1_f32, re, ed)
}

func Serghides2(re, ed float64) (float64, error) { return pair(C.rm_friction_serghides_2, re, ed) }

func Serghides2F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_serghides_2_f32, re, ed)
}

func Tsal1989(re, ed float64) (float64, error) { return pair(C.rm_friction_tsal_1989, re, ed) }

func Tsal1989F32(re, ed float32) (float32, error) { return pair32(C.rm_friction_tsal_1989_f32, re, ed) }

func Manadilli1997(re, ed float64) (float64, error) {
	return pair(C.rm_friction_manadilli_1997, re, ed)
}

func Manadilli1997F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_manadilli_1997_f32, re, ed)
}

func Romeo2002(re, ed float64) (float64, error) { return pair(C.rm_friction_romeo_2002, re, ed) }

func Romeo2002F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_romeo_2002_f32, re, ed)
}

func SonnadGoudar2006(re, ed float64) (float64, error) {
	return pair(C.rm_friction_sonnad_goudar_2006, re, ed)
}

func SonnadGoudar2006F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_sonnad_goudar_2006_f32, re, ed)
}

func RaoKumar2007(re, ed float64) (float64, error) { return pair(C.rm_friction_rao_kumar_2007, re, ed) }

func RaoKumar2007F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_rao_kumar_2007_f32, re, ed)
}

func Buzzelli2008(re, ed float64) (float64, error) { return pair(C.rm_friction_buzzelli_2008, re, ed) }

func Buzzelli2008F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_buzzelli_2008_f32, re, ed)
}

func AvciKaragoz2009(re, ed float64) (float64, error) {
	return pair(C.rm_friction_avci_karagoz_2009, re, ed)
}

func AvciKaragoz2009F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_avci_karagoz_2009_f32, re, ed)
}

func Papaevangelo2010(re, ed float64) (float64, error) {
	return pair(C.rm_friction_papaevangelo_2010, re, ed)
}

func Papaevangelo2010F32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_papaevangelo_2010_f32, re, ed)
}

func Brkic2011One(re, ed float64) (float64, error) { return pair(C.rm_friction_brkic_2011_1, re, ed) }

func Brkic2011OneF32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_brkic_2011_1_f32, re, ed)
}

func Brkic2011Two(re, ed float64) (float64, error) { return pair(C.rm_friction_brkic_2011_2, re, ed) }

func Brkic2011TwoF32(re, ed float32) (float32, error) {
	return pair32(C.rm_friction_brkic_2011_2_f32, re, ed)
}

func Fang2011(re, ed float64) (float64, error) { return pair(C.rm_friction_fang_2011, re, ed) }

func Fang2011F32(re, ed float32) (float32, error) { return pair32(C.rm_friction_fang_2011_f32, re, ed) }

func FrictionFactor(re, ed float64) (float64, error) {
	return method(C.rm_friction_friction_factor_with, ff.Method(C.RM_FRICTION_METHOD_CLAMOND), re, ed)
}

func FrictionFactorF32(re, ed float32) (float32, error) {
	return method32(C.rm_friction_friction_factor_with_f32, ff.Method(C.RM_FRICTION_METHOD_CLAMOND), re, ed)
}

func FrictionFactorWith(m ff.Method, re, ed float64) (float64, error) {
	return method(C.rm_friction_friction_factor_with, m, re, ed)
}

func FrictionFactorWithF32(m ff.Method, re, ed float32) (float32, error) {
	return method32(C.rm_friction_friction_factor_with_f32, m, re, ed)
}

func DarcyWeisbach(fd, l, d, rho, v float64) (float64, error) {
	return darcy(C.rm_friction_darcy_weisbach, fd, l, d, rho, v)
}

func DarcyWeisbachF32(fd, l, d, rho, v float32) (float32, error) {
	return darcy32(C.rm_friction_darcy_weisbach_f32, fd, l, d, rho, v)
}

func OnePhaseDp(m, rho, mu, d, roughness, l float64) (float64, error) {
	return pressure(C.rm_friction_one_phase_dp, m, rho, mu, d, roughness, l)
}

func OnePhaseDpF32(m, rho, mu, d, roughness, l float32) (float32, error) {
	return pressure32(C.rm_friction_one_phase_dp_f32, m, rho, mu, d, roughness, l)
}
