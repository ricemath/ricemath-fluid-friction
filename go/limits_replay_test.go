package fluidfriction

import (
	"math"
	"strings"
	"testing"
)

func TestLimitsReplay(t *testing.T) {
	t.Run("float64", func(t *testing.T) { replayLimits[float64](t, 278) })
	t.Run("float32", func(t *testing.T) { replayLimits[float32](t, 276) })
}

func replayLimits[T Float](t *testing.T, colebrookRows int) {
	t.Helper()
	for _, tc := range []struct {
		name          string
		f             func(T, T) (T, error)
		rows, noValue int
	}{
		{"laminar", func(re, _ T) (T, error) { return Laminar(re) }, 12, 0},
		{"colebrook", Colebrook[T], colebrookRows, 0},
		{"clamond", Clamond[T], 190, 0},
		{"blasius", func(re, _ T) (T, error) { return Blasius(re) }, 9, 0},
		{"prandtl_von_karman_nikuradse", func(re, _ T) (T, error) { return PrandtlVonKarmanNikuradse(re) }, 25, 0},
		{"von_karman", func(_, ed T) (T, error) { return VonKarman(ed) }, 11, 1},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replay(t, tc.name, tc.f)
			if r.rows != tc.rows || r.noValue != tc.noValue {
				t.Errorf("rows=%d no-value=%d, want %d/%d", r.rows, r.noValue, tc.rows, tc.noValue)
			}
			t.Logf("largest route O error: %g eps; band rows: %d", r.maxOErr, r.bandRows)
		})
	}
}

func TestFixturesHoldThePlanFunctions(t *testing.T) {
	const functions = "laminar colebrook clamond blasius prandtl_von_karman_nikuradse von_karman moody alshul_1952 wood_1966 churchill_1973 eck_1973 jain_1976 swamee_jain_1976 churchill_1977 chen_1979 round_1980 shacham_1980 barr_1981 zigrang_sylvester_1 zigrang_sylvester_2 haaland serghides_1 serghides_2 tsal_1989 manadilli_1997 romeo_2002 sonnad_goudar_2006 rao_kumar_2007 buzzelli_2008 avci_karagoz_2009 papaevangelo_2010 brkic_2011_1 brkic_2011_2 fang_2011 friction_factor"
	for _, file := range []string{"friction.tsv", "friction_f32.tsv"} {
		names := map[string]bool{}
		for _, row := range readFriction(t, file) {
			names[row.function] = true
			if row.o != nil && (!finite(*row.o) || *row.o <= 0) || row.k < 16 {
				t.Errorf("%s: invalid fixture row %+v", file, row)
			}
		}
		want := strings.Fields(functions)
		if len(names) != len(want) {
			t.Errorf("%s: %d functions, want %d", file, len(names), len(want))
		}
		for _, name := range want {
			if !names[name] {
				t.Errorf("%s: missing %s", file, name)
			}
		}
	}
}

func TestReplayRejectsValueForNoValueRow(t *testing.T) {
	for _, row := range readFriction(t, "friction.tsv") {
		if row.function != "von_karman" || row.o != nil {
			continue
		}
		var r report
		failures := checkFrictionRow[float64](row, 1, nil, &r)
		if len(failures) != 1 || !strings.Contains(failures[0], "von_karman re=") || !strings.Contains(failures[0], "ed=") || !strings.Contains(failures[0], "NoValue") {
			t.Fatalf("missing contextual NoValue failure: %v", failures)
		}
		return
	}
	t.Fatal("missing no-value fixture row")
}

func TestReplayRejectsAcceptedNaNRe(t *testing.T) {
	bad := func(re, ed float64) (float64, error) {
		if math.IsNaN(re) {
			return 1, nil
		}
		return Colebrook(re, ed)
	}
	failures := checkInvalid(bad, true, true)
	if len(failures) != 1 || !strings.Contains(failures[0], "re=NaN") {
		t.Fatalf("missing invalid re failure: %v", failures)
	}
}

func TestReplayPressureAdapters(t *testing.T) {
	t.Run("float64", func(t *testing.T) { checkPressureAdapters[float64](t) })
	t.Run("float32", func(t *testing.T) { checkPressureAdapters[float32](t) })
}

func checkPressureAdapters[T Float](t *testing.T) {
	t.Helper()
	rows := readPressure[T](t)
	i := 0
	pressure := replayPressure(t, func(m, rho, mu, d, roughness, l T) (T, error) {
		row := rows[i]
		i++
		if [6]T{m, rho, mu, d, roughness, l} != [6]T{T(row.m), T(row.rho), T(row.mu), T(row.d), T(row.roughness), T(row.l)} {
			t.Errorf("pressure row %d: wrong arguments", i)
		}
		return T(row.dp), nil
	})
	i = 0
	darcy := replayDarcyWeisbach(t, func(fd, l, d, rho, v T) (T, error) {
		row := rows[i]
		i++
		if [5]T{fd, l, d, rho, v} != [5]T{T(row.fd), T(row.l), T(row.d), T(row.rho), T(row.v)} {
			t.Errorf("Darcy-Weisbach row %d: wrong arguments", i)
		}
		return T(row.dp), nil
	})
	if pressure != 129 || darcy != 129 {
		t.Errorf("pressure=%d Darcy-Weisbach=%d rows, want 129 each", pressure, darcy)
	}
	row := &rows[0]
	if len(checkDP("pressure", T(2*row.dp), nil, row)) == 0 || len(checkDP("pressure", T(0), ErrNoValue, row)) == 0 {
		t.Fatal("pressure checks accepted an incorrect value or error")
	}
}
