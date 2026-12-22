package com.ricemath.fluidfriction;

import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Checks that java/README.md shows the example, its real output, an error example and every function. */
public final class ReadmeTest {
    private ReadmeTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String readme = Files.readString(Path.of("java/README.md"));
        PrintStream saved = System.out;
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        System.setOut(new PrintStream(bytes, true, StandardCharsets.UTF_8));
        try {
            example.Example.main(new String[0]);
        } finally {
            System.setOut(saved);
        }
        String output = bytes.toString(StandardCharsets.UTF_8).replace("\r\n", "\n");
        Check.that(readme.contains("```text\n" + output + "```"), "README does not show the output of the example");
        Check.that(output.contains("INVALID_INPUT"), "the example has no error output");
        String example = Files.readString(Path.of("java/src/test/java/example/Example.java"));
        String mainBody = example.substring(example.indexOf("double dp"), example.indexOf("    }\n}"));
        for (String line : mainBody.split("\n")) {
            Check.that(readme.contains(line.strip()), "README misses the example line " + line);
        }
        String header = Files.readString(Path.of("capi/include/ricemath_fluid_friction.h"));
        Matcher m = Pattern.compile("rm_friction_(\\w+)\\(").matcher(header);
        while (m.find()) {
            String name = m.group(1).replaceAll("_f32$", "");
            if (name.startsWith("status_") || name.startsWith("method_") || name.equals("version")
                || name.equals("laminar_transition_pipe")) {
                continue;
            }
            Check.that(readme.contains("### " + Check.camel(name) + "\n"), "README has no section for " + name);
        }
        System.out.println("ReadmeTest ok");
    }
}
