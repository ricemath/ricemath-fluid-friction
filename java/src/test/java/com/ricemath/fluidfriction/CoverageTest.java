package com.ricemath.fluidfriction;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Lists the functions of the C header and fails when one has neither a Java method nor a named reason. */
public final class CoverageTest {
    /** Functions with no public Java method, each with the reason that java/README.md gives. */
    private static final List<String> EXCEPTIONS =
        List.of("status_kind", "status_input", "status_name", "pipe_pressure_drop", "pipe_pressure_drop_f32");

    private CoverageTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fluid_friction.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Matcher m = Pattern.compile("^(?:int32_t|double|const char \\*) ?\\*?rm_friction_(\\w+)\\(", Pattern.MULTILINE)
            .matcher(header);
        List<String> names = m.results().map(x -> x.group(1)).toList();
        int count = 0;
        for (String name : names) {
            count++;
            if (EXCEPTIONS.contains(name)) {
                Check.that(readme.contains("`" + Check.camel(name) + "`") || readme.contains("`rm_friction_" + name + "`"),
                    "README does not name the reason for " + name);
                continue;
            }
            if ((name.endsWith("_ratio") || name.endsWith("_i64"))
                    && names.contains(name.substring(0, name.lastIndexOf('_')))) {
                Check.that(readme.contains("`_ratio`") && readme.contains("`_i64`")
                        && readme.contains("the forms of this language come with its own task"),
                    "README does not explain the missing number forms");
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String base = f32 ? name.substring(0, name.length() - 4) : name;
            String java = switch (base) {
                case "method_count" -> "methodCount";
                case "method_name" -> "methodName";
                case "laminar_transition_pipe" -> "laminarTransitionPipe";
                default -> Check.camel(base);
            };
            final Class<?> type = f32 ? float.class : double.class;
            boolean found = Arrays.stream(FluidFriction.class.getMethods()).anyMatch(
                x -> x.getName().equals(java)
                    && (x.getParameterCount() == 0 || Arrays.asList(x.getParameterTypes()).contains(type)
                        || x.getParameterTypes()[0] == Method.class));
            Check.that(found, "rm_friction_" + name + " has no Java method " + java + " and no exception entry");
        }
        Check.that(count == 179, "the header has " + count + " functions, the test expects 179");
        System.out.println("CoverageTest ok: " + count + " functions");
    }
}
