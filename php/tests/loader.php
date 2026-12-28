<?php

declare(strict_types=1);

// Loader: the order of the places, and the error text that names what was tried.

require __DIR__ . '/check.php';

use RiceMath\FluidFriction\ErrorKind;
use RiceMath\FluidFriction\Library;

$real = getenv('RICEMATH_FLUID_FRICTION_LIB');
Check::that(is_string($real) && is_file($real), 'this test needs RICEMATH_FLUID_FRICTION_LIB');

$c = Library::candidates();
Check::that($c[0][0] === 'RICEMATH_FLUID_FRICTION_LIB' && $c[0][1] === $real, 'env first');
Check::that($c[1][0] === 'php/lib' && str_ends_with($c[1][1], '/lib/' . Library::fileName()), 'php/lib second');
Check::that(end($c)[0] === 'system search' && end($c)[1] === Library::fileName(), 'system search last');

// A child process with a bad path and no library in php/lib/ or on the system must fail with the list.
$code = 'require ' . var_export(__DIR__ . '/check.php', true) . ';'
    . 'try { RiceMath\FluidFriction\FluidFriction::version(); echo "LOADED"; }'
    . 'catch (RiceMath\FluidFriction\FluidFrictionException $e) { echo $e->kind->name, "|", $e->getMessage(); }';
$cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
$env = ['RICEMATH_FLUID_FRICTION_LIB' => '/nonexistent/libx.so', 'PATH' => (string) getenv('PATH')];
$proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
$out = stream_get_contents($pipes[1]);
fclose($pipes[1]);
fclose($pipes[2]);
proc_close($proc);
if (is_file(dirname(__DIR__) . '/lib/' . Library::fileName())) {
    Check::that(str_contains($out, 'LOADED'), 'php/lib is used after a bad path: ' . $out);
} else {
    Check::that(str_starts_with($out, ErrorKind::LibraryNotFound->name . '|'), 'not found: ' . $out);
    Check::that(str_contains($out, '/nonexistent/libx.so'), 'names the env path: ' . $out);
    Check::that(str_contains($out, 'lib/' . Library::fileName()), 'names php/lib: ' . $out);
}

// With the variable set to the real library, the call works.
Check::that(RiceMath\FluidFriction\FluidFriction::version() !== '', 'loads with the variable');
exit(Check::finish('loader'));
