package fluidfriction

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-friction-rust/go/internal/fixture"
)

type frictionRow struct {
	function           string
	re, ed, o, x, band *float64
	inRange, mono      bool
	k                  float64
}

type report struct {
	rows, noValue, bandRows int
	maxOErr                 float64
}

func fixtureFile[T Float](kind string) string {
	if is32[T]() {
		return kind + "_f32.tsv"
	}
	return kind + ".tsv"
}

func readTable(t *testing.T, file, columns string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Join(table.Columns, "\t") != columns {
		t.Fatalf("%s: unexpected columns %v", file, table.Columns)
	}
	return table
}

func fixtureNumber(t *testing.T, field string) *float64 {
	t.Helper()
	v, ok, err := fixture.Float(field)
	if err != nil {
		t.Fatalf("bad fixture number %q: %v", field, err)
	}
	if !ok {
		return nil
	}
	return &v
}

func readFriction(t *testing.T, file string) []frictionRow {
	t.Helper()
	table := readTable(t, file, "function\tre\ted\tin_range\to\to_dec\tx\tk\tband\tmono")
	rows := make([]frictionRow, 0, len(table.Rows))
	for _, f := range table.Rows {
		rows = append(rows, frictionRow{
			function: f[0], re: fixtureNumber(t, f[1]), ed: fixtureNumber(t, f[2]),
			inRange: f[3] == "1", o: fixtureNumber(t, f[4]), x: fixtureNumber(t, f[6]),
			k: *fixtureNumber(t, f[7]), band: fixtureNumber(t, f[8]), mono: f[9] == "yes",
		})
	}
	return rows
}

func orDefault(p *float64, fallback float64) float64 {
	if p != nil {
		return *p
	}
	return fallback
}

// All route arithmetic uses float64, as in tests/common/mod.rs, with the epsilon of T.
func checkFrictionRow[T Float](row frictionRow, value T, err error, r *report) []string {
	at := fmt.Sprintf("%s re=%g ed=%g", row.function, orDefault(row.re, 1), orDefault(row.ed, 0))
	fail := func(reason string) []string { return []string{at + ": " + reason} }
	if row.o == nil {
		r.noValue++
		if !errors.Is(err, ErrNoValue) {
			return fail(fmt.Sprintf("O: expected NoValue, got %g, %v", value, err))
		}
		return nil
	}
	if err != nil {
		return fail(fmt.Sprintf("error %v", err))
	}
	y, o, e := float64(value), *row.o, float64(epsilon[T]())
	if !finite(y) || y <= 0 {
		return fail(fmt.Sprintf("P: value %g is not finite and positive", y))
	}
	var failures []string
	oErr := math.Abs(y-o) / (e * math.Abs(o))
	r.maxOErr = math.Max(r.maxOErr, oErr)
	if oErr > row.k {
		failures = append(failures, fail(fmt.Sprintf("O: %g eps from oracle (k=%g)", oErr, row.k))...)
	}
	if row.x != nil {
		x := *row.x
		bound := float64(row.k*e*math.Abs(x)) + math.Abs(x-o)
		if math.Abs(y-x) > bound {
			failures = append(failures, fail(fmt.Sprintf("X: %g vs fluids %g (bound %g)", y, x, bound))...)
		}
	}
	if row.band != nil && row.inRange {
		r.bandRows++
		c, cerr := Colebrook(T(orDefault(row.re, 1)), T(orDefault(row.ed, 0)))
		if cerr != nil {
			failures = append(failures, fail(fmt.Sprintf("P: colebrook gives %v", cerr))...)
		} else {
			bound := float64(*row.band*float64(c)) + 2*row.k*e*float64(c)
			if math.Abs(y-float64(c)) > bound {
				failures = append(failures, fail(fmt.Sprintf("P: outside band %g of colebrook %g", *row.band, c))...)
			}
		}
	}
	return failures
}

func checkInvalid[T Float](f func(T, T) (T, error), usesRe, usesEd bool) []string {
	var failures []string
	check := func(re, ed T, name string) {
		y, err := f(re, ed)
		var input *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != name {
			failures = append(failures, fmt.Sprintf("P: re=%g ed=%g gives %g, %v, not InvalidInput %s", re, ed, y, err, name))
		}
	}
	if usesRe {
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
			check(T(bad), T(1e-4), "re")
		}
	}
	if usesEd {
		for _, bad := range []float64{-1e-3, math.NaN(), math.Inf(1)} {
			check(T(1e5), T(bad), "ed")
		}
	}
	return failures
}

func replay[T Float](t *testing.T, function string, f func(re, ed T) (T, error)) report {
	t.Helper()
	var r report
	var failures []string
	var lines [][4]float64 // ed, re, y, k
	usesRe, usesEd := false, false
	for _, row := range readFriction(t, fixtureFile[T]("friction")) {
		if row.function != function {
			continue
		}
		r.rows++
		usesRe, usesEd = usesRe || row.re != nil, usesEd || row.ed != nil
		re, ed := orDefault(row.re, 1), orDefault(row.ed, 0)
		y, err := f(T(re), T(ed))
		failures = append(failures, checkFrictionRow(row, y, err, &r)...)
		if row.o != nil && err == nil && finite(y) && y > 0 && row.mono {
			lines = append(lines, [4]float64{orDefault(row.ed, 0), orDefault(row.re, 0), float64(y), row.k})
		}
	}
	if r.rows == 0 {
		failures = append(failures, "no rows for "+function)
	}
	slices.SortFunc(lines, func(a, b [4]float64) int {
		for i := range a {
			if a[i] < b[i] {
				return -1
			}
			if a[i] > b[i] {
				return 1
			}
		}
		return 0
	})
	for i := 1; i < len(lines); i++ {
		a, b := lines[i-1], lines[i]
		if a[0] == b[0] && b[2] > float64(2*a[3]*float64(epsilon[T]())*a[2])+a[2] {
			failures = append(failures, fmt.Sprintf("%s ed=%g: P: value rises from re=%g (%g) to re=%g (%g)", function, a[0], a[1], a[2], b[1], b[2]))
		}
	}
	failures = append(failures, checkInvalid(f, usesRe, usesEd)...)
	reportFailures(t, function, failures)
	return r
}

func reportFailures(t *testing.T, label string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("%s: %d failures:\n%s", label, len(failures), strings.Join(failures, "\n"))
	}
}

type pressureRow struct {
	m, rho, mu, d, roughness, l, v, re, fd, dp, k float64
	x                                             *float64
}

func readPressure[T Float](t *testing.T) []pressureRow {
	t.Helper()
	table := readTable(t, fixtureFile[T]("pressure"), "m\trho\tmu\td\troughness\tl\tv\tre\tfd\tdp\tdp_dec\tx\tk")
	rows := make([]pressureRow, 0, len(table.Rows))
	for _, f := range table.Rows {
		n := func(i int) float64 { return *fixtureNumber(t, f[i]) }
		rows = append(rows, pressureRow{n(0), n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8), n(9), n(12), fixtureNumber(t, f[11])})
	}
	return rows
}

func checkDP[T Float](at string, y T, err error, row *pressureRow) []string {
	if err != nil {
		return []string{fmt.Sprintf("%s: error %v", at, err)}
	}
	var failures []string
	e := float64(epsilon[T]())
	if math.Abs(float64(y)-row.dp) > row.k*e*row.dp {
		failures = append(failures, fmt.Sprintf("%s: O: %g vs oracle %g", at, y, row.dp))
	}
	if row.x != nil && math.Abs(float64(y)-*row.x) > float64(row.k*e*(*row.x))+math.Abs(*row.x-row.dp) {
		failures = append(failures, fmt.Sprintf("%s: X: %g vs fluids %g", at, y, *row.x))
	}
	return failures
}

func replayPressure[T Float](t *testing.T, f func(T, T, T, T, T, T) (T, error)) int {
	t.Helper()
	rows := readPressure[T](t)
	failures := make([]string, 0, len(rows))
	for _, row := range rows {
		y, err := f(T(row.m), T(row.rho), T(row.mu), T(row.d), T(row.roughness), T(row.l))
		failures = append(failures, checkDP(fmt.Sprintf("one_phase_dp %+v", row), y, err, &row)...)
	}
	reportFailures(t, "pressure", failures)
	return len(rows)
}

func replayDarcyWeisbach[T Float](t *testing.T, f func(T, T, T, T, T) (T, error)) int {
	t.Helper()
	rows := readPressure[T](t)
	failures := make([]string, 0, len(rows))
	for _, row := range rows {
		y, err := f(T(row.fd), T(row.l), T(row.d), T(row.rho), T(row.v))
		failures = append(failures, checkDP(fmt.Sprintf("darcy_weisbach %+v", row), y, err, &row)...)
	}
	reportFailures(t, "pressure", failures)
	return len(rows)
}
