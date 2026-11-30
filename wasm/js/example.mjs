import { readFileSync } from 'node:fs';
import { FrictionError, METHODS, load } from './fluid-friction.js';

const ff = await load(readFileSync(process.argv[2]));

console.log(ff.f64.colebrook(1e5, 1e-4).toPrecision(15));
console.log(ff.f32.haaland(1e5, 1e-4).toPrecision(6));
for (const name of METHODS) {
  console.log(name, ff.f64.friction_factor_with(name, 1e5, 1e-4).toPrecision(12));
}
console.log(ff.f64.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1).toPrecision(12), 'Pa');

try {
  ff.f64.colebrook(-1, 1e-4);
} catch (error) {
  if (!(error instanceof FrictionError)) throw error;
  console.log(error.status, error.code, error.input);
}
