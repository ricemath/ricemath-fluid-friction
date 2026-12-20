//go:build cgo && ricemath_capi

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

	ff "ricemath.com/fluid-friction"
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

// Laminar calls the C library rm_friction_laminar.
func Laminar(r float64) (float64, error) { return unary(C.fnptr(C.rm_friction_laminar), r, "re") }

// LaminarF32 calls the C library rm_friction_laminar_f32.
func LaminarF32(r float32) (float32, error) {
	return unary(C.fnptr(C.rm_friction_laminar_f32), r, "re")
}

// Colebrook calls the C library rm_friction_colebrook.
func Colebrook(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_colebrook), r, e) }

// ColebrookF32 calls the C library rm_friction_colebrook_f32.
func ColebrookF32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_colebrook_f32), r, e)
}

// Clamond calls the C library rm_friction_clamond.
func Clamond(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_clamond), r, e) }

// ClamondF32 calls the C library rm_friction_clamond_f32.
func ClamondF32(r, e float32) (float32, error) { return pair(C.fnptr(C.rm_friction_clamond_f32), r, e) }

// Blasius calls the C library rm_friction_blasius.
func Blasius(r float64) (float64, error) { return unary(C.fnptr(C.rm_friction_blasius), r, "re") }

// BlasiusF32 calls the C library rm_friction_blasius_f32.
func BlasiusF32(r float32) (float32, error) {
	return unary(C.fnptr(C.rm_friction_blasius_f32), r, "re")
}

// PrandtlVonKarmanNikuradse calls the C library rm_friction_prandtl_von_karman_nikuradse.
func PrandtlVonKarmanNikuradse(r float64) (float64, error) {
	return unary(C.fnptr(C.rm_friction_prandtl_von_karman_nikuradse), r, "re")
}

// PrandtlVonKarmanNikuradseF32 calls the C library rm_friction_prandtl_von_karman_nikuradse_f32.
func PrandtlVonKarmanNikuradseF32(r float32) (float32, error) {
	return unary(C.fnptr(C.rm_friction_prandtl_von_karman_nikuradse_f32), r, "re")
}

// VonKarman calls the C library rm_friction_von_karman.
func VonKarman(e float64) (float64, error) { return unary(C.fnptr(C.rm_friction_von_karman), e, "ed") }

// VonKarmanF32 calls the C library rm_friction_von_karman_f32.
func VonKarmanF32(e float32) (float32, error) {
	return unary(C.fnptr(C.rm_friction_von_karman_f32), e, "ed")
}

// Moody calls the C library rm_friction_moody.
func Moody(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_moody), r, e) }

// MoodyF32 calls the C library rm_friction_moody_f32.
func MoodyF32(r, e float32) (float32, error) { return pair(C.fnptr(C.rm_friction_moody_f32), r, e) }

// Alshul1952 calls the C library rm_friction_alshul_1952.
func Alshul1952(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_alshul_1952), r, e) }

// Alshul1952F32 calls the C library rm_friction_alshul_1952_f32.
func Alshul1952F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_alshul_1952_f32), r, e)
}

// Wood1966 calls the C library rm_friction_wood_1966.
func Wood1966(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_wood_1966), r, e) }

// Wood1966F32 calls the C library rm_friction_wood_1966_f32.
func Wood1966F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_wood_1966_f32), r, e)
}

// Churchill1973 calls the C library rm_friction_churchill_1973.
func Churchill1973(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_churchill_1973), r, e)
}

// Churchill1973F32 calls the C library rm_friction_churchill_1973_f32.
func Churchill1973F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_churchill_1973_f32), r, e)
}

// Eck1973 calls the C library rm_friction_eck_1973.
func Eck1973(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_eck_1973), r, e) }

// Eck1973F32 calls the C library rm_friction_eck_1973_f32.
func Eck1973F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_eck_1973_f32), r, e)
}

// Jain1976 calls the C library rm_friction_jain_1976.
func Jain1976(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_jain_1976), r, e) }

// Jain1976F32 calls the C library rm_friction_jain_1976_f32.
func Jain1976F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_jain_1976_f32), r, e)
}

// SwameeJain1976 calls the C library rm_friction_swamee_jain_1976.
func SwameeJain1976(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_swamee_jain_1976), r, e)
}

// SwameeJain1976F32 calls the C library rm_friction_swamee_jain_1976_f32.
func SwameeJain1976F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_swamee_jain_1976_f32), r, e)
}

// Churchill1977 calls the C library rm_friction_churchill_1977.
func Churchill1977(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_churchill_1977), r, e)
}

// Churchill1977F32 calls the C library rm_friction_churchill_1977_f32.
func Churchill1977F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_churchill_1977_f32), r, e)
}

// Chen1979 calls the C library rm_friction_chen_1979.
func Chen1979(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_chen_1979), r, e) }

// Chen1979F32 calls the C library rm_friction_chen_1979_f32.
func Chen1979F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_chen_1979_f32), r, e)
}

// Round1980 calls the C library rm_friction_round_1980.
func Round1980(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_round_1980), r, e) }

// Round1980F32 calls the C library rm_friction_round_1980_f32.
func Round1980F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_round_1980_f32), r, e)
}

// Shacham1980 calls the C library rm_friction_shacham_1980.
func Shacham1980(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_shacham_1980), r, e)
}

// Shacham1980F32 calls the C library rm_friction_shacham_1980_f32.
func Shacham1980F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_shacham_1980_f32), r, e)
}

// Barr1981 calls the C library rm_friction_barr_1981.
func Barr1981(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_barr_1981), r, e) }

// Barr1981F32 calls the C library rm_friction_barr_1981_f32.
func Barr1981F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_barr_1981_f32), r, e)
}

// ZigrangSylvester1 calls the C library rm_friction_zigrang_sylvester_1.
func ZigrangSylvester1(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_zigrang_sylvester_1), r, e)
}

// ZigrangSylvester1F32 calls the C library rm_friction_zigrang_sylvester_1_f32.
func ZigrangSylvester1F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_zigrang_sylvester_1_f32), r, e)
}

// ZigrangSylvester2 calls the C library rm_friction_zigrang_sylvester_2.
func ZigrangSylvester2(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_zigrang_sylvester_2), r, e)
}

// ZigrangSylvester2F32 calls the C library rm_friction_zigrang_sylvester_2_f32.
func ZigrangSylvester2F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_zigrang_sylvester_2_f32), r, e)
}

// Haaland calls the C library rm_friction_haaland.
func Haaland(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_haaland), r, e) }

// HaalandF32 calls the C library rm_friction_haaland_f32.
func HaalandF32(r, e float32) (float32, error) { return pair(C.fnptr(C.rm_friction_haaland_f32), r, e) }

// Serghides1 calls the C library rm_friction_serghides_1.
func Serghides1(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_serghides_1), r, e) }

// Serghides1F32 calls the C library rm_friction_serghides_1_f32.
func Serghides1F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_serghides_1_f32), r, e)
}

// Serghides2 calls the C library rm_friction_serghides_2.
func Serghides2(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_serghides_2), r, e) }

// Serghides2F32 calls the C library rm_friction_serghides_2_f32.
func Serghides2F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_serghides_2_f32), r, e)
}

// Tsal1989 calls the C library rm_friction_tsal_1989.
func Tsal1989(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_tsal_1989), r, e) }

// Tsal1989F32 calls the C library rm_friction_tsal_1989_f32.
func Tsal1989F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_tsal_1989_f32), r, e)
}

// Manadilli1997 calls the C library rm_friction_manadilli_1997.
func Manadilli1997(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_manadilli_1997), r, e)
}

// Manadilli1997F32 calls the C library rm_friction_manadilli_1997_f32.
func Manadilli1997F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_manadilli_1997_f32), r, e)
}

// Romeo2002 calls the C library rm_friction_romeo_2002.
func Romeo2002(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_romeo_2002), r, e) }

// Romeo2002F32 calls the C library rm_friction_romeo_2002_f32.
func Romeo2002F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_romeo_2002_f32), r, e)
}

// SonnadGoudar2006 calls the C library rm_friction_sonnad_goudar_2006.
func SonnadGoudar2006(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_sonnad_goudar_2006), r, e)
}

// SonnadGoudar2006F32 calls the C library rm_friction_sonnad_goudar_2006_f32.
func SonnadGoudar2006F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_sonnad_goudar_2006_f32), r, e)
}

// RaoKumar2007 calls the C library rm_friction_rao_kumar_2007.
func RaoKumar2007(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_rao_kumar_2007), r, e)
}

// RaoKumar2007F32 calls the C library rm_friction_rao_kumar_2007_f32.
func RaoKumar2007F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_rao_kumar_2007_f32), r, e)
}

// Buzzelli2008 calls the C library rm_friction_buzzelli_2008.
func Buzzelli2008(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_buzzelli_2008), r, e)
}

// Buzzelli2008F32 calls the C library rm_friction_buzzelli_2008_f32.
func Buzzelli2008F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_buzzelli_2008_f32), r, e)
}

// AvciKaragoz2009 calls the C library rm_friction_avci_karagoz_2009.
func AvciKaragoz2009(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_avci_karagoz_2009), r, e)
}

// AvciKaragoz2009F32 calls the C library rm_friction_avci_karagoz_2009_f32.
func AvciKaragoz2009F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_avci_karagoz_2009_f32), r, e)
}

// Papaevangelo2010 calls the C library rm_friction_papaevangelo_2010.
func Papaevangelo2010(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_papaevangelo_2010), r, e)
}

// Papaevangelo2010F32 calls the C library rm_friction_papaevangelo_2010_f32.
func Papaevangelo2010F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_papaevangelo_2010_f32), r, e)
}

// Brkic2011One calls the C library rm_friction_brkic_2011_1.
func Brkic2011One(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_brkic_2011_1), r, e)
}

// Brkic2011OneF32 calls the C library rm_friction_brkic_2011_1_f32.
func Brkic2011OneF32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_brkic_2011_1_f32), r, e)
}

// Brkic2011Two calls the C library rm_friction_brkic_2011_2.
func Brkic2011Two(r, e float64) (float64, error) {
	return pair(C.fnptr(C.rm_friction_brkic_2011_2), r, e)
}

// Brkic2011TwoF32 calls the C library rm_friction_brkic_2011_2_f32.
func Brkic2011TwoF32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_brkic_2011_2_f32), r, e)
}

// Fang2011 calls the C library rm_friction_fang_2011.
func Fang2011(r, e float64) (float64, error) { return pair(C.fnptr(C.rm_friction_fang_2011), r, e) }

// Fang2011F32 calls the C library rm_friction_fang_2011_f32.
func Fang2011F32(r, e float32) (float32, error) {
	return pair(C.fnptr(C.rm_friction_fang_2011_f32), r, e)
}

// FrictionFactor calls FrictionFactorWith using the Clamond method.
func FrictionFactor(r, e float64) (float64, error) { return FrictionFactorWith(ff.MethodClamond, r, e) }

// FrictionFactorF32 calls FrictionFactorWithF32 using the Clamond method.
func FrictionFactorF32(r, e float32) (float32, error) {
	return FrictionFactorWithF32(ff.MethodClamond, r, e)
}

// FrictionFactorWith calls the C library rm_friction_friction_factor_with.
func FrictionFactorWith(m ff.Method, r, e float64) (float64, error) {
	return method(C.fnptr(C.rm_friction_friction_factor_with), m, r, e)
}

// FrictionFactorWithF32 calls the C library rm_friction_friction_factor_with_f32.
func FrictionFactorWithF32(m ff.Method, r, e float32) (float32, error) {
	return method(C.fnptr(C.rm_friction_friction_factor_with_f32), m, r, e)
}

// DarcyWeisbach calls the C library rm_friction_darcy_weisbach.
func DarcyWeisbach(fd, l, d, rho, v float64) (float64, error) {
	return darcy(C.fnptr(C.rm_friction_darcy_weisbach), fd, l, d, rho, v)
}

// DarcyWeisbachF32 calls the C library rm_friction_darcy_weisbach_f32.
func DarcyWeisbachF32(fd, l, d, rho, v float32) (float32, error) {
	return darcy(C.fnptr(C.rm_friction_darcy_weisbach_f32), fd, l, d, rho, v)
}

// OnePhaseDp calls the C library rm_friction_one_phase_dp.
func OnePhaseDp(m, rho, mu, d, e, l float64) (float64, error) {
	return pressure(C.fnptr(C.rm_friction_one_phase_dp), m, rho, mu, d, e, l)
}

// OnePhaseDpF32 calls the C library rm_friction_one_phase_dp_f32.
func OnePhaseDpF32(m, rho, mu, d, e, l float32) (float32, error) {
	return pressure(C.fnptr(C.rm_friction_one_phase_dp_f32), m, rho, mu, d, e, l)
}
