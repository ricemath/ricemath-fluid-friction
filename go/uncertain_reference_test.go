package fluidfriction

import (
	"bytes"
	"math"
	"os"
	"testing"

	"ricemath.com/fluid-friction/internal/fixture"
)

const (
	referenceCopy      = "testdata/uncertain_reference.tsv"
	referenceCanonical = "../tests/data/uncertain_reference.tsv"
)

type refEntry struct {
	prop func(x, sd []float64, corr [][]float64) (Propagated, error)
	in   int // number of inputs of the function
}

// refTol is the relative tolerance of the Rust replay of the same table.
// The chen_1979 gradient at ed = 0 has a one-sided limit that the generator
// reaches only to about 1e-7 (the term ed^1.1098 has a slow numeric limit). The
// exact slope from the formula is 40.14034234, which the Go gradient gives.
func refTol(name string, ed float64) float64 {
	if name == "chen_1979" && ed == 0 {
		return 1e-6
	}
	return 1e-9
}

func refClose(got, want, tol float64) bool {
	return math.Abs(got-want) <= tol*math.Abs(want)+1e-30
}

func refPropagators() map[string]refEntry {
	return map[string]refEntry{
		"colebrook":                      {ColebrookPropagate, 2},
		"moody":                          {MoodyPropagate, 2},
		"alshul_1952":                    {Alshul1952Propagate, 2},
		"wood_1966":                      {Wood1966Propagate, 2},
		"churchill_1973":                 {Churchill1973Propagate, 2},
		"eck_1973":                       {Eck1973Propagate, 2},
		"jain_1976":                      {Jain1976Propagate, 2},
		"swamee_jain_1976":               {SwameeJain1976Propagate, 2},
		"churchill_1977":                 {Churchill1977Propagate, 2},
		"chen_1979":                      {Chen1979Propagate, 2},
		"clamond":                        {ClamondPropagate, 2},
		"avci_karagoz_2009":              {AvciKaragoz2009Propagate, 2},
		"papaevangelo_2010":              {Papaevangelo2010Propagate, 2},
		"brkic_2011_1":                   {Brkic2011OnePropagate, 2},
		"brkic_2011_2":                   {Brkic2011TwoPropagate, 2},
		"fang_2011":                      {Fang2011Propagate, 2},
		"friction_factor":                {FrictionFactorPropagate, 2},
		"rectangular_hydraulic_diameter": {RectangularHydraulicDiameterPropagate, 2},
		"annular_hydraulic_diameter":     {AnnularHydraulicDiameterPropagate, 2},
		"laminar":                        {LaminarPropagate, 1},
		"blasius":                        {BlasiusPropagate, 1},
		"prandtl_von_karman_nikuradse":   {PrandtlVonKarmanNikuradsePropagate, 1},
		"von_karman":                     {VonKarmanPropagate, 1},
		"rectangular_laminar_product":    {RectangularLaminarProductPropagate, 1},
		"annular_laminar_product":        {AnnularLaminarProductPropagate, 1},
	}
}

func TestGoUncertainReferenceTableReplay(t *testing.T) {
	table, err := fixture.Read(referenceCopy)
	if err != nil {
		t.Fatal(err)
	}
	props := refPropagators()
	seen := map[string]int{}
	for _, row := range table.Rows {
		name := row[0]
		p, ok := props[name]
		if !ok {
			t.Errorf("%s: no Go function for this reference row", name)
			continue
		}
		num := func(col int) float64 {
			v, _, err := fixture.Float(row[col])
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			return v
		}
		x, want := []float64{num(1), num(2)}, []float64{num(4), num(5)}
		switch {
		case name == "von_karman":
			x, want = []float64{num(2)}, []float64{num(5)}
		case p.in == 1:
			x, want = []float64{num(1)}, []float64{num(4)}
		}
		// A standard deviation of 0 gives the plain value and the gradient.
		got, err := p.prop(x, make([]float64, len(x)), nil)
		if err != nil {
			t.Errorf("%s %v: %v", name, x, err)
			continue
		}
		seen[name]++
		if !refClose(got.Output.Value, num(3), 1e-9) {
			t.Errorf("%s %v: value %v want %v", name, x, got.Output.Value, num(3))
		}
		if got.Output.StdDev != 0 {
			t.Errorf("%s %v: std_dev %v want 0", name, x, got.Output.StdDev)
		}
		if len(got.Gradient) != len(want) {
			t.Errorf("%s %v: gradient length %d", name, x, len(got.Gradient))
			continue
		}
		for i := range want {
			if !refClose(got.Gradient[i], want[i], refTol(name, num(2))) {
				t.Errorf("%s %v: gradient[%d] %v want %v", name, x, i, got.Gradient[i], want[i])
			}
		}
	}
	for name := range props {
		if seen[name] == 0 {
			t.Errorf("%s: no row replayed", name)
		}
	}
}

func TestGoUncertainReferenceCopyMatchesCanonical(t *testing.T) {
	canonical, err := os.ReadFile(referenceCanonical)
	if err != nil {
		t.Skip("standalone module: canonical table not present")
	}
	copyData, err := os.ReadFile(referenceCopy)
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(canonical, copyData) {
		t.Fatal(referenceCopy + " differs from tests/data/uncertain_reference.tsv")
	}
}
