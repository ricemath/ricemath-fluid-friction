package example;

import com.ricemath.fluidfriction.FluidFriction;
import com.ricemath.fluidfriction.FluidFrictionException;

/** The example of java/README.md. */
public final class Example {
    private Example() {
    }

    /**
     * Prints a pressure drop, a friction factor and one error.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double dp = FluidFriction.onePhaseDp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0);
        System.out.printf("pressure drop: %.4f Pa%n", dp);
        System.out.printf("colebrook: %.10f%n", FluidFriction.colebrook(1e5, 1e-4));
        try {
            FluidFriction.colebrook(-1.0, 0.0);
        } catch (FluidFrictionException e) {
            System.out.println(e.kind() + " at input " + e.inputIndex() + " (" + e.kindName() + ")");
        }
    }
}
