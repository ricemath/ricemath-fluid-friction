package example;

import com.ricemath.fluidfriction.FluidFriction;
import com.ricemath.fluidfriction.Measured;
import com.ricemath.fluidfriction.UncertainResult;

/** The example of the uncertainty section of java/README.md. */
public final class MeasuredExample {
    private MeasuredExample() {
    }

    /**
     * Prints the plain call and the measured call side by side.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double plain = FluidFriction.colebrook(1e5, 1e-4);
        UncertainResult measured = FluidFriction.colebrook(new Measured(1e5, 1e3), new Measured(1e-4, 1e-5));
        System.out.printf("plain:    %.10f%n", plain);
        System.out.printf("measured: %.10f +/- %.10f%n", measured.value(), measured.stdDev());
        System.out.println("same nominal bits: " + (Double.doubleToRawLongBits(plain)
            == Double.doubleToRawLongBits(measured.value())));
    }
}
