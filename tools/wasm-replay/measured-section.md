## Measured inputs

Plain calls do not change. They take numbers and return a number, as shown above.

If you also know how far each input can be wrong, pass `{ value, stdDev }` in the place of a number. The arguments keep their order, and a plain number is exact. The call then returns `value`, `stdDev`, `gradient` and `warnings`. Both calls below give the same `value` bits:

```js
const f = ff.f64.colebrook(1e5, 1e-4);
// f is a number.

const m = ff.f64.colebrook({ value: 1e5, stdDev: 500 }, 1e-4);
// m.value === f; m.stdDev is the standard deviation of the result;
// m.gradient holds the slope of the result for each input, in the order of the arguments.
```

- The standard deviation has the unit of its value. It must be finite and not negative. Otherwise the call throws a `FrictionError` with `code` `bad_std_dev`, `input` set to the name of the argument and `detail` equal to `std_dev`.
- The inputs are treated as independent: the combined deviation is the square root of the sum of the squares of each slope times its deviation. If two of your inputs share a source of error, they are correlated, and this result is wrong for them. Use the gradient with your own correlations: the variance is the sum over all pairs of `gradient[i] * gradient[j] * correlation[i][j] * stdDev[i] * stdDev[j]`.
- A RiceMath `Uncertain` object is refused with a `TypeError`, because it would lose its correlations here. Pass `{ value, stdDev }` records.
- A value within two standard deviations of a limit of the function, or of a seam where the formula changes, gives `warnings` with `{ kind: "near_limit", input }`. The same text goes to `console.warn`. At a seam the deviation is `u + s`, where `u` is the largest deviation over the nearby sides and `s` is the step of the output. If `s` is more than `0.01 * u`, the result is not available and the call throws a `FrictionError` with `code` `unavailable`.
- `rectangular_laminar_product` and `annular_laminar_product` take plain numbers only.
