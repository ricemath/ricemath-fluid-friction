package com.ricemath.fluidfriction;

import java.util.ArrayList;
import java.util.List;

/** Tests the error exception and calls from 4 threads. */
public final class ErrorAndThreadTest {
    private ErrorAndThreadTest() {
    }

    private static FluidFrictionException expect(Runnable r) {
        try {
            r.run();
        } catch (FluidFrictionException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        FluidFrictionException e = expect(() -> FluidFriction.colebrook(-1.0, 0.0));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.inputIndex() == 0, "re: " + e.getMessage());
        e = expect(() -> FluidFriction.colebrook(1e5, -1.0));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.inputIndex() == 1 && e.kindName().equals("invalid_input"), "ed");
        e = expect(() -> FluidFriction.colebrook(Float.NaN, 0.0f));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.inputIndex() == 0, "nan float");
        e = expect(() -> FluidFriction.darcyWeisbach(0.02, 1.0, 0.1, 1000.0, 0.0));
        Check.that(e.kind() == ErrorKind.NO_VALUE && e.inputIndex() == -1, "no value");
        e = expect(() -> FluidFriction.vonKarman(-0.5));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT, "von karman");
        Check.that(FluidFriction.methodCount() == Method.values().length, "method count");
        Check.that(FluidFriction.methodName(Method.MOODY).equals("moody"), "method name");
        Check.that(FluidFriction.laminarTransitionPipe() == 2040.0, "transition");
        Check.that(!FluidFriction.version().isEmpty(), "version");
        double expected = FluidFriction.frictionFactorWith(Method.HAALAND, 1e5, 1e-3);
        List<Thread> threads = new ArrayList<>();
        List<Throwable> failures = java.util.Collections.synchronizedList(new ArrayList<>());
        for (int t = 0; t < 4; t++) {
            Thread th = new Thread(() -> {
                try {
                    for (int i = 0; i < 20000; i++) {
                        Check.that(FluidFriction.frictionFactorWith(Method.HAALAND, 1e5, 1e-3) == expected, "value changed");
                        expect(() -> FluidFriction.colebrook(-1.0, 0.0));
                    }
                } catch (Throwable x) {
                    failures.add(x);
                }
            });
            threads.add(th);
            th.start();
        }
        for (Thread th : threads) {
            th.join();
        }
        Check.that(failures.isEmpty(), "thread failure: " + failures);
        System.out.println("ErrorAndThreadTest ok");
    }
}
