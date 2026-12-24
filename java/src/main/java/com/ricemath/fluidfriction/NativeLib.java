package com.ricemath.fluidfriction;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Locale;

/** Finds the C library and makes the method handles of its functions. */
@SuppressWarnings("restricted")
final class NativeLib {
    /** The system property that names the library file. */
    static final String PROPERTY = "ricemath.fluid-friction.lib";
    /** The environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_FLUID_FRICTION_LIB";
    private static final String BASE = "ricemath_fluid_friction_capi";

    private static final SymbolLookup LOOKUP = load();
    private static final Linker LINKER = Linker.nativeLinker();
    private static final MethodHandle STATUS_KIND = raw("rm_friction_status_kind",
        FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
    private static final MethodHandle STATUS_INPUT = raw("rm_friction_status_input",
        FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
    private static final MethodHandle STATUS_NAME = raw("rm_friction_status_name",
        FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));

    private NativeLib() {
    }

    /** Returns the expected file name of the library on this system. */
    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return BASE + ".dll";
        }
        if (os.contains("mac")) {
            return "lib" + BASE + ".dylib";
        }
        return "lib" + BASE + ".so";
    }

    /** Returns the platform name of this system, for example linux-x86_64. */
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String name = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : os.contains("linux") ? "linux" : os.replace(' ', '-');
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String cpu = switch (arch) {
            case "amd64", "x86_64", "x64" -> "x86_64";
            case "aarch64", "arm64" -> "aarch64";
            default -> arch;
        };
        return name + "-" + cpu;
    }

    private static SymbolLookup load() {
        Arena arena = Arena.global();
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(ENVIRONMENT);
        }
        if (path != null && !path.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(path), arena);
            } catch (RuntimeException e) {
                throw failure("cannot load the file " + path, e);
            }
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + fileName();
        try (InputStream in = NativeLib.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-fluid-friction");
                Path file = dir.resolve(fileName());
                Arena bundled = Arena.ofShared();
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    // Unload first so Windows permits removal of the DLL.
                    bundled.close();
                    try {
                        Files.deleteIfExists(file);
                        Files.deleteIfExists(dir);
                    } catch (IOException e) {
                        System.err.println("Cannot remove the temporary library " + file + ": " + e.getMessage());
                    }
                }, "ricemath-library-cleanup"));
                Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(file, bundled);
            }
        } catch (IOException | RuntimeException e) {
            throw failure("cannot load the library packed in the jar for the platform " + platform, e);
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), arena);
        } catch (RuntimeException e) {
            throw failure("the jar holds no library for the platform " + platform, e);
        }
    }

    private static IllegalStateException failure(String why, Throwable cause) {
        return new IllegalStateException(why + ". Set the system property " + PROPERTY
            + " or the environment variable " + ENVIRONMENT + " to the file " + fileName() + ".", cause);
    }

    private static MethodHandle raw(String symbol, FunctionDescriptor descriptor) {
        MemorySegment address = LOOKUP.find(symbol).orElseThrow(
            () -> failure("the library has no function " + symbol, null));
        return LINKER.downcallHandle(address, descriptor);
    }

    static MethodHandle handle(String symbol, FunctionDescriptor descriptor) {
        return raw(symbol, descriptor);
    }

    static String string(MethodHandle handle, Integer argument) {
        try {
            MemorySegment text = argument == null ? (MemorySegment) handle.invoke() : (MemorySegment) handle.invoke((int) argument);
            return text.reinterpret(256).getString(0);
        } catch (Throwable t) {
            throw unexpected(t);
        }
    }

    static FluidFrictionException error(int status) {
        try {
            int kind = (int) STATUS_KIND.invokeExact(status);
            int input = (int) STATUS_INPUT.invokeExact(status);
            String name = string(STATUS_NAME, status);
            ErrorKind k = switch (kind) {
                case 1 -> ErrorKind.INVALID_INPUT;
                case 2 -> ErrorKind.NO_VALUE;
                case 3 -> ErrorKind.NULL_POINTER;
                case 4 -> ErrorKind.PANIC;
                case 5 -> ErrorKind.UNKNOWN_ERROR;
                case 6 -> ErrorKind.UNKNOWN_METHOD;
                case 7 -> ErrorKind.BAD_STD_DEV;
                case 8 -> ErrorKind.BAD_CORRELATION;
                case 9 -> ErrorKind.UNAVAILABLE;
                default -> ErrorKind.UNKNOWN;
            };
            return new FluidFrictionException(k, input, name);
        } catch (Throwable t) {
            throw unexpected(t);
        }
    }

    static RuntimeException unexpected(Throwable t) {
        if (t instanceof RuntimeException r) {
            return r;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new IllegalStateException("native call failed", t);
    }
}
