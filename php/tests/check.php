<?php

declare(strict_types=1);

// Small helpers for the test programs: count checks and exit with 1 when one failed.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    throw new ErrorException($msg, 0, $no, $file, $line);
});

require dirname(__DIR__) . '/src/autoload.php';

/** The state of the checks of this program. */
final class Check
{
    public static int $failed = 0;
    public static int $passed = 0;

    public static function that(bool $condition, string $what): void
    {
        if ($condition) {
            self::$passed++;
            return;
        }
        self::$failed++;
        if (self::$failed <= 20) {
            fwrite(STDERR, "FAIL: $what\n");
        }
    }

    /** Return the exception that a call throws, or null. */
    public static function throws(callable $call): ?RiceMath\FluidFriction\FluidFrictionException
    {
        try {
            $call();
        } catch (RiceMath\FluidFriction\FluidFrictionException $e) {
            return $e;
        }
        return null;
    }

    /** Print the summary and return the exit code. */
    public static function finish(string $name): int
    {
        if (self::$failed > 0) {
            fwrite(STDERR, "$name: " . self::$failed . " check(s) failed\n");
            return 1;
        }
        echo "$name ok: " . self::$passed . " checks\n";
        return 0;
    }

    /** Return the lower camel case PHP method name of a C name (as tools/gen_php.py does). */
    public static function camel(string $name): string
    {
        $out = '';
        $prev = '';
        foreach (explode('_', $name) as $i => $tok) {
            if ($i === 0) {
                $out = $tok;
            } elseif (ctype_digit($tok)) {
                $out .= (ctype_digit(substr($prev, -1)) ? '_' : '') . $tok;
            } else {
                $out .= ucfirst($tok);
            }
            $prev = $tok;
        }
        return $out;
    }

    /** Return the names of the functions in the C headers, without the prefix. */
    public static function headerNames(): array
    {
        $names = [];
        foreach (['ricemath_fluid_friction.h', 'ricemath_fluid_friction_uncertain.h'] as $h) {
            $text = file_get_contents(dirname(__DIR__, 2) . '/capi/include/' . $h);
            $text = (string) preg_replace('~/\*.*?\*/~s', '', (string) $text);
            preg_match_all('/\brm_friction_(\w+)\(/', $text, $m);
            foreach ($m[1] as $n) {
                $names[$n] = true;
            }
        }
        return array_keys($names);
    }
}
