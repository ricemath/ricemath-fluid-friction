package com.ricemath.fluidfriction;

import java.nio.file.Files;
import java.nio.file.Path;

/** Compares the duct functions with tests/data/duct_laminar.tsv, read in place, and checks one invalid input. */
public final class DuctTest {
    private DuctTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when the reference file cannot be read
     */
    public static void main(String[] args) throws Exception {
        double tol = 64 * Math.ulp(1.0);
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/duct_laminar.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            String[] f = line.split("\t");
            double a = Double.parseDouble(f[1]);
            double b = Double.parseDouble(f[2]);
            double want = Double.parseDouble(f[3]);
            double got = switch (f[0]) {
                case "rectangular_laminar_product" -> FluidFriction.rectangularLaminarProduct(a);
                case "annular_laminar_product" -> FluidFriction.annularLaminarProduct(a);
                case "rectangular_hydraulic_diameter" -> FluidFriction.rectangularHydraulicDiameter(a, b);
                case "annular_hydraulic_diameter" -> FluidFriction.annularHydraulicDiameter(a, b);
                default -> throw new AssertionError("unknown function " + f[0]);
            };
            Check.that(Math.abs(got - want) <= tol * Math.abs(want), f[0] + " row " + count + " gave " + got + ", want " + want);
            count++;
        }
        Check.that(count == 57, "expected 57 reference rows, read " + count);
        Check.that(FluidFriction.rectangularLaminarProduct(1.0f) > 0.0f, "float call");
        boolean thrown = false;
        try {
            FluidFriction.annularLaminarProduct(1.0);
        } catch (FluidFrictionException e) {
            thrown = e.kind() == ErrorKind.INVALID_INPUT;
        }
        Check.that(thrown, "radius ratio 1 must be INVALID_INPUT");
        System.out.println("DuctTest ok: " + count + " rows");
    }
}
