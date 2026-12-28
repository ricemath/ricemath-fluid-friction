<?php

declare(strict_types=1);

// Errors: kind, input position, kind name, detail text, and the types of the results.

require __DIR__ . '/check.php';

use RiceMath\FluidFriction\ErrorKind;
use RiceMath\FluidFriction\FluidFriction as F;
use RiceMath\FluidFriction\Measured;
use RiceMath\FluidFriction\Method;

$e = Check::throws(static fn () => F::colebrook(-1.0, 0.0));
Check::that($e !== null && $e->kind === ErrorKind::InvalidInput && $e->inputIndex === 0, 're');
$e = Check::throws(static fn () => F::colebrook(1e5, -1.0));
Check::that($e !== null && $e->inputIndex === 1 && $e->kindName === 'invalid_input', 'ed');
$e = Check::throws(static fn () => F::colebrookF32(NAN, 0.0));
Check::that($e !== null && $e->kind === ErrorKind::InvalidInput && $e->inputIndex === 0, 'nan float');
$e = Check::throws(static fn () => F::darcyWeisbach(0.02, 1.0, 0.1, 1000.0, 0.0));
Check::that($e !== null && $e->kind === ErrorKind::NoValue && $e->inputIndex === -1, 'no value');
$e = Check::throws(static fn () => F::vonKarman(-0.5));
Check::that($e !== null && $e->kind === ErrorKind::InvalidInput, 'von karman');
$e = Check::throws(static fn () => F::colebrookU(new Measured(1e5, -1.0), new Measured(1e-4)));
Check::that($e !== null && $e->kind === ErrorKind::BadStdDev && $e->detail === 'std_dev', 'bad std_dev');
$e = Check::throws(static fn () => F::colebrookPropagate([1e5, 1e-4], [1.0, 0.0], [[1.0, 5.0], [5.0, 1.0]]));
Check::that($e !== null && $e->kind === ErrorKind::BadCorrelation && $e->detail === 'correlation', 'bad correlation');
$e = Check::throws(static fn () => F::colebrookPropagate([1e5], [1.0]));
Check::that($e !== null && $e->kind === ErrorKind::InvalidInput && $e->inputIndex === -1, 'array length');
$e = Check::throws(static fn () => F::frictionFactorWith(99, 1e5, 1e-3));
Check::that($e !== null, 'unknown method');
$e = Check::throws(static fn () => F::pipePressureDrop(-1.0, 1000.0, 1e-3, 0.1, 0.0, 10.0, 9.81));
Check::that($e !== null && $e->inputIndex === 0, 'pipe volume_flow is input 0');

Check::that(F::methodCount() === count(Method::cases()), 'method count');
Check::that(F::methodName(Method::Moody) === 'moody', 'method name');
Check::that(F::laminarTransitionPipe() === 2040.0, 'transition');
Check::that(F::version() !== '', 'version');
Check::that(F::laminar(1000.0) === 0.064, 'laminar');

$r = F::colebrookU(new Measured(1e5, 100.0), new Measured(1e-4));
Check::that($r->stdDev > 0.0 && $r->noteKind() === 0 && $r->noteInput() === -1, 'measured result');
$p = F::pipePressureDrop(0.01, 1000.0, 1e-3, 0.1, 0.0, 10.0, 9.81);
Check::that($p->pressureDrop > 0.0 && $p->regime === 1, 'pipe record');
$f = F::colebrookF32(1e5, 1e-4);
Check::that(abs($f - F::colebrook(1e5, 1e-4)) < 1e-6, 'float form near double form');
Check::that(F::statusInput(1 + 256 * 2) === 1, 'status input');
exit(Check::finish('errors'));
