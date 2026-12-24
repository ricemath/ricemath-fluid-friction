package fluidfriction

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

const ductPath = "tests/data/duct_laminar.tsv"

func ductEvaluate[T Float](t *testing.T, name string, a, b T) (T, error) {
	t.Helper()
	switch name {
	case "rectangular_laminar_product":
		return RectangularLaminarProduct(a)
	case "annular_laminar_product":
		return AnnularLaminarProduct(a)
	case "rectangular_hydraulic_diameter":
		return RectangularHydraulicDiameter(a, b)
	case "annular_hydraulic_diameter":
		return AnnularHydraulicDiameter(a, b)
	}
	t.Fatalf("unknown function %q", name)
	return 0, nil
}

func ductRule(t *testing.T, prefix string) string {
	t.Helper()
	for _, line := range strings.Split(string(repoFile(t, ductPath)), "\n") {
		if rest, ok := strings.CutPrefix(line, prefix); ok {
			return rest
		}
	}
	t.Fatalf("no header line %q", prefix)
	return ""
}

func ductCoefficient(t *testing.T, rule string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(strings.Fields(rule)[0], 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func TestDuctLaminarReference(t *testing.T) {
	rules := strings.SplitN(ductRule(t, "# O: "), "; ", 2)
	tol64 := ductCoefficient(t, rules[0]) * 0x1p-52
	tol32 := ductCoefficient(t, rules[1]) * 0x1p-23
	var rows [][]string
	for _, line := range strings.Split(string(repoFile(t, ductPath)), "\n") {
		if line == "" || line[0] == '#' || strings.HasPrefix(line, "function\t") {
			continue
		}
		rows = append(rows, strings.Split(line, "\t"))
	}
	if len(rows) < 50 {
		t.Fatalf("rows=%d, want all four functions", len(rows))
	}
	for _, row := range rows {
		a, errA := strconv.ParseFloat(row[1], 64)
		b, errB := strconv.ParseFloat(row[2], 64)
		want, errW := strconv.ParseFloat(row[3], 64)
		if errA != nil || errB != nil || errW != nil {
			t.Fatalf("bad row %q: %v %v %v", row, errA, errB, errW)
		}
		got, err := ductEvaluate(t, row[0], a, b)
		if err != nil || math.Abs(got-want) > tol64*want {
			t.Errorf("%s(%v, %v) = %v, %v; want %v", row[0], a, b, got, err, want)
		}
		a32, b32 := float32(a), float32(b)
		if float64(a32) == a && float64(b32) == b {
			got32, err := ductEvaluate(t, row[0], a32, b32)
			if err != nil || math.Abs(float64(got32)-want) > tol32*want {
				t.Errorf("f32 %s(%v, %v) = %v, %v; want %v", row[0], a, b, got32, err, want)
			}
		}
	}
}

func TestDuctLaminarInvalid(t *testing.T) {
	_, err := RectangularLaminarProduct(1.5)
	requireInputName(t, err, "aspect_ratio")
	_, err = RectangularLaminarProduct(math.NaN())
	requireInputName(t, err, "aspect_ratio")
	_, err = AnnularLaminarProduct(1.0)
	requireInputName(t, err, "radius_ratio")
	_, err = AnnularLaminarProduct(-0.5)
	requireInputName(t, err, "radius_ratio")
	_, err = RectangularHydraulicDiameter(0.0, 1.0)
	requireInputName(t, err, "width")
	_, err = RectangularHydraulicDiameter(1.0, math.Inf(1))
	requireInputName(t, err, "height")
	_, err = AnnularHydraulicDiameter(2.0, 1.0)
	requireInputName(t, err, "inner_radius")
	_, err = AnnularHydraulicDiameter(-1.0, 1.0)
	requireInputName(t, err, "inner_radius")
	_, err = AnnularHydraulicDiameter(0.0, 0.0)
	requireInputName(t, err, "outer_radius")
}
