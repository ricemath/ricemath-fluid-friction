package com.ricemath.fluidfriction;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Checks bundled loading, process cleanup and the missing-platform diagnostic. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs each loader check in a separate process to isolate initialization.
     *
     * @param args child mode, or empty for the parent
     * @throws Exception when the check fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            if (args[0].equals("missing")) {
                try {
                    FluidFriction.laminar(1000.0);
                    throw new AssertionError("missing platform loaded a library");
                } catch (ExceptionInInitializerError e) {
                    String message = e.getCause().getMessage();
                    Check.that(message.contains("unsupported-test-cpu"), "missing platform in error: " + message);
                    Check.that(message.contains("ricemath.fluid-friction.lib"), "missing property in error: " + message);
                }
            } else {
                FluidFriction.laminar(1000.0);
            }
            return;
        }
        Path temporary = Files.createTempDirectory(Path.of("target").toAbsolutePath(), "java-loader-test");
        try {
            for (String mode : List.of("bundled", "missing")) {
                List<String> command = new ArrayList<>(List.of(
                    Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                    "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                    "-Djava.io.tmpdir=" + temporary));
                if (mode.equals("missing")) {
                    command.add("-Dos.arch=unsupported-test-cpu");
                }
                command.addAll(List.of("-cp", System.getProperty("java.class.path"), LoaderTest.class.getName(), mode));
                ProcessBuilder builder = new ProcessBuilder(command).inheritIO();
                builder.environment().remove("RICEMATH_FLUID_FRICTION_LIB");
                builder.environment().remove("LD_LIBRARY_PATH");
                builder.environment().remove("DYLD_LIBRARY_PATH");
                Process child = builder.start();
                if (!child.waitFor(20, java.util.concurrent.TimeUnit.SECONDS)) {
                    child.destroyForcibly();
                    throw new AssertionError("loader child timed out: " + mode);
                }
                Check.that(child.exitValue() == 0, "loader child failed: " + mode);
                try (var files = Files.list(temporary)) {
                    Check.that(files.findAny().isEmpty(), "loader left a temporary file or folder");
                }
            }
        } finally {
            try (var files = Files.walk(temporary)) {
                for (Path file : files.sorted(java.util.Comparator.reverseOrder()).toList()) {
                    Files.delete(file);
                }
            }
        }
        System.out.println("LoaderTest ok");
    }
}
