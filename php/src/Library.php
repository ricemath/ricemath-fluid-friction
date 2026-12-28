<?php

declare(strict_types=1);

namespace RiceMath\FluidFriction;

/** Loads the C library once and turns C results into PHP values. */
final class Library
{
    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the FFI object. Order: RICEMATH_FLUID_FRICTION_LIB, php/lib/, system search. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_fluid_friction_capi.dylib',
            'Windows' => 'ricemath_fluid_friction_capi.dll',
            default => 'libricemath_fluid_friction_capi.so',
        };
    }

    /**
     * Return the places to try, in order, as pairs of a label and a path.
     *
     * @return list<array{0: string, 1: string}>
     */
    public static function candidates(): array
    {
        $out = [];
        $env = getenv('RICEMATH_FLUID_FRICTION_LIB');
        if (is_string($env) && $env !== '') {
            $out[] = ['RICEMATH_FLUID_FRICTION_LIB', $env];
        }
        $out[] = ['php/lib', dirname(__DIR__) . '/lib/' . self::fileName()];
        $out[] = ['system search', self::fileName()];
        return $out;
    }

    private static function load(): \FFI
    {
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new FluidFrictionException(ErrorKind::LibraryNotFound, -1, 'library_not_found', 'declarations.h is missing');
        }
        $tried = [];
        foreach (self::candidates() as [$label, $path]) {
            if ($label !== 'system search' && !is_file($path)) {
                $tried[] = $label . ': ' . $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $label . ': ' . $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new FluidFrictionException(
            ErrorKind::LibraryNotFound,
            -1,
            'library_not_found',
            'tried ' . implode('; ', $tried)
        );
    }

    /** Throw the exception for a status that is not 0. */
    public static function check(\FFI $ffi, int $status, ?string $detail = null): void
    {
        if ($status === 0) {
            return;
        }
        $code = $ffi->rm_friction_status_kind($status);
        $input = $ffi->rm_friction_status_input($status);
        $name = self::text($ffi->rm_friction_status_name($status));
        $kind = ErrorKind::fromCode($code);
        if ($name === 'unknown' && $kind !== ErrorKind::Unknown) {
            $name = strtolower((string) preg_replace('/(?<!^)[A-Z]/', '_$0', $kind->name));
        }
        throw new FluidFrictionException($kind, $input, $name, $detail);
    }

    /** Return the text of a C string that FFI gives as a string, a pointer or null. */
    public static function text(mixed $value): string
    {
        if (is_string($value)) {
            return $value;
        }
        if ($value instanceof \FFI\CData) {
            return \FFI::string($value);
        }
        return '';
    }

    /** Return the detail text of an error_detail output, or null. */
    public static function detail(\FFI\CData $slot): ?string
    {
        $value = $slot[0];
        if ($value === null) {
            return null;
        }
        $text = self::text($value);
        return $text === '' ? null : $text;
    }

    /** Return a C measured struct for a Measured object. */
    public static function measured(\FFI $ffi, string $ctype, Measured $m): \FFI\CData
    {
        $c = $ffi->new($ctype);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** Return the result of a call with measured inputs. */
    public static function measuredResult(\FFI\CData $out): UncertainResult
    {
        return new UncertainResult($out->value, $out->std_dev, $out->note);
    }

    /**
     * Return the C buffers of a propagate call.
     *
     * @param array<int, float|int> $x
     * @param array<int, float|int> $stdDev
     * @param array<int, array<int, float|int>>|null $correlation n rows of n numbers
     * @return array<string, \FFI\CData|null>
     */
    public static function buffers(\FFI $ffi, string $ctype, int $n, array $x, array $stdDev, ?array $correlation): array
    {
        self::requireCount($x, $n, 'x');
        self::requireCount($stdDev, $n, 'std_dev');
        $b = [
            'x' => $ffi->new($ctype . '[' . $n . ']'),
            'sd' => $ffi->new($ctype . '[' . $n . ']'),
            'corr' => null,
            'value' => $ffi->new($ctype . '[1]'),
            'sdOut' => $ffi->new($ctype . '[1]'),
            'note' => $ffi->new('int32_t[1]'),
            'grad' => $ffi->new($ctype . '[' . $n . ']'),
            'detail' => $ffi->new('char*[1]'),
        ];
        for ($i = 0; $i < $n; $i++) {
            $b['x'][$i] = (float) array_values($x)[$i];
            $b['sd'][$i] = (float) array_values($stdDev)[$i];
        }
        if ($correlation !== null) {
            self::requireCount($correlation, $n, 'correlation');
            $b['corr'] = $ffi->new($ctype . '[' . ($n * $n) . ']');
            foreach (array_values($correlation) as $i => $row) {
                self::requireCount($row, $n, 'correlation');
                foreach (array_values($row) as $j => $v) {
                    $b['corr'][$i * $n + $j] = (float) $v;
                }
            }
        }
        return $b;
    }

    /**
     * Return the result of a propagate call.
     *
     * @param array<string, \FFI\CData|null> $b
     */
    public static function propagateResult(\FFI $ffi, array $b, int $status): UncertainResult
    {
        self::check($ffi, $status, self::detail($b['detail']));
        $gradient = [];
        for ($i = 0; $i < count($b['x']); $i++) {
            $gradient[] = $b['grad'][$i];
        }
        return new UncertainResult($b['value'][0], $b['sdOut'][0], $b['note'][0], $gradient);
    }

    /** @param array<mixed> $values */
    private static function requireCount(array $values, int $n, string $what): void
    {
        if (count($values) !== $n) {
            throw new FluidFrictionException(ErrorKind::InvalidInput, -1, 'invalid_input', $what . ' needs ' . $n . ' items');
        }
    }
}
