package com.ricemath.fluidfriction;

/** Small helpers for the test programs. */
final class Check {
    private Check() {
    }

    static void that(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder out = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            if (Character.isDigit(parts[i].charAt(0)) && Character.isDigit(parts[i - 1].charAt(0))) {
                out.append('_').append(parts[i]);
            } else {
                out.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
            }
        }
        return out.toString();
    }
}
