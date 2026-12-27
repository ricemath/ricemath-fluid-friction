<?php

declare(strict_types=1);

// Replays the data that the Java tests replay (ReplayTest and ReferenceReplayTest) with the same
// tolerances, in double and in float. A function with no replay data is named, not failed.

require __DIR__ . '/check.php';

use RiceMath\FluidFriction\ErrorKind;
use RiceMath\FluidFriction\FluidFriction as F;
use RiceMath\FluidFriction\Measured;

$root = dirname(__DIR__, 2);
const EPS64 = 2.220446049250313e-16; // 2^-52
const EPS32 = 1.1920928955078125e-7; // 2^-23

/** @return list<list<string>> the data rows of a tab file, without comments and the header */
function rows(string $path): array
{
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    Check::that($lines !== false, "cannot read $path");
    $out = [];
    foreach ($lines ?: [] as $line) {
        if ($line === '' || trim($line) === '' || $line[0] === '#') {
            continue;
        }
        $out[] = explode("\t", $line);
    }
    array_shift($out);
    return $out;
}

function close(float $a, float $b, float $rel): bool
{
    return abs($a - $b) <= $rel * abs($b) + 1e-30;
}

$covered = [];

function friction(string $file, string $suffix, float $eps): int
{
    global $covered;
    $n = 0;
    foreach (rows($file) as $r) {
        $method = Check::camel($r[0]) . $suffix;
        $covered[$r[0]] = true;
        $hasRe = $r[1] !== '-';
        $hasEd = $r[2] !== '-';
        $args = [];
        if ($hasRe) {
            $args[] = (float) $r[1];
        }
        if ($hasEd) {
            $args[] = (float) $r[2];
        }
        $y = null;
        try {
            $y = F::$method(...$args);
        } catch (RiceMath\FluidFriction\FluidFrictionException $e) {
            Check::that($e->kind === ErrorKind::NoValue, "$method: " . $e->getMessage());
        }
        $at = basename($file) . " $r[0] re=$r[1] ed=$r[2]";
        if ($r[4] === '-') {
            Check::that($y === null, "$at: expected an error, got $y");
        } else {
            $o = (float) $r[4];
            $k = (float) $r[7];
            Check::that($y !== null, "$at: unexpected NO_VALUE");
            if ($y !== null) {
                Check::that(abs($y - $o) <= $k * $eps * abs($o), "$at: $y is far from $o");
                if ($r[6] !== '-') {
                    $x = (float) $r[6];
                    Check::that(abs($y - $x) <= $k * $eps * abs($x) + abs($x - $o), "$at: route X $y");
                }
            }
        }
        $n++;
    }
    return $n;
}

function pressure(string $file, string $suffix, float $eps): int
{
    global $covered;
    $covered['one_phase_dp'] = $covered['darcy_weisbach'] = true;
    $n = 0;
    foreach (rows($file) as $r) {
        $dp = (float) $r[9];
        $x = (float) $r[11];
        $k = (float) $r[12];
        $a = F::{'onePhaseDp' . $suffix}((float) $r[0], (float) $r[1], (float) $r[2], (float) $r[3], (float) $r[4], (float) $r[5]);
        $b = F::{'darcyWeisbach' . $suffix}((float) $r[8], (float) $r[5], (float) $r[3], (float) $r[1], (float) $r[6]);
        foreach ([$a, $b] as $y) {
            Check::that(abs($y - $dp) <= $k * $eps * abs($dp), "$file row $n: $y vs $dp");
            Check::that(abs($y - $x) <= $k * $eps * abs($x) + abs($x - $dp), "$file row $n X: $y");
        }
        $n++;
    }
    return $n;
}

function reference(string $file): int
{
    global $covered;
    $n = 0;
    foreach (rows($file) as $f) {
        $name = Check::camel($f[0]);
        $covered[$f[0]] = true;
        $one = $f[1] === '-' || $f[2] === '-';
        $x = $one ? [(float) ($f[1] === '-' ? $f[2] : $f[1])] : [(float) $f[1], (float) $f[2]];
        $want = (float) $f[3];
        $w = $one ? [(float) ($f[1] === '-' ? $f[5] : $f[4])] : [(float) $f[4], (float) $f[5]];
        $nominal = F::$name(...$x);
        $measured = F::{$name . 'U'}(...array_map(static fn (float $v) => Measured::exact($v), $x));
        $prop = F::{$name . 'Propagate'}($x, array_fill(0, count($x), 0.0));
        foreach ([$measured, $prop] as $res) {
            Check::that(close($res->value, $want, 1e-9), "$f[0]: value $res->value");
            Check::that($res->stdDev === 0.0, "$f[0]: stdDev");
            Check::that(pack('d', $res->value) === pack('d', $nominal), "$f[0]: nominal bits");
        }
        Check::that(count($prop->gradient) === count($w), "$f[0]: gradient length");
        foreach ($w as $i => $g) {
            Check::that(close($prop->gradient[$i], $g, 1e-5), "$f[0]: gradient $i {$prop->gradient[$i]}");
        }
        $sd = array_fill(0, count($x), 0.0);
        $sd[0] = abs($x[0]) * 1e-3;
        $s = F::{$name . 'Propagate'}($x, $sd);
        Check::that(close($s->stdDev, abs($s->gradient[0]) * $sd[0], 1e-9), "$f[0]: stdDev from gradient");
        $n++;
    }
    return $n;
}

$a = friction("$root/tests/fixtures/friction.tsv", '', EPS64);
$b = friction("$root/tests/fixtures/friction_f32.tsv", 'F32', EPS32);
$c = pressure("$root/tests/fixtures/pressure.tsv", '', EPS64);
$d = pressure("$root/tests/fixtures/pressure_f32.tsv", 'F32', EPS32);
$e = reference("$root/tests/data/uncertain_reference.tsv");
Check::that($a > 4000 && $b > 4000 && $c > 100 && $d > 100 && $e >= 40, 'too few rows');
echo "replay rows: friction $a, friction float $b, pressure $c, pressure float $d, measured $e\n";

// The data of the Java tests has no rows for these functions: say so (not a failure).
$why = 'the Java replay tests have no rows for it';
foreach (Check::headerNames() as $name) {
    $base = (string) preg_replace('/(_f32)?(_u|_propagate)?(_f32)?$/', '', $name);
    if (!isset($covered[$base]) && !str_starts_with($name, 'status_') && !in_array($name, ['version', 'method_count', 'method_name', 'laminar_transition_pipe', 'note_text'], true)) {
        $missing[$base] = true;
    }
}
foreach (array_keys($missing ?? []) as $name) {
    echo "no replay data: $name ($why)\n";
}
exit(Check::finish('replay'));
