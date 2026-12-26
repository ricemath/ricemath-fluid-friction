# Methods: uncertain numbers

`Measured` holds a value and a standard deviation of the same float type. Its methods do no calculation on the numbers.

## Measured::new

What it calculates: a `Measured` number from `value` and `std_dev`, in the unit of the value.

Equation: none.

Valid range: `std_dev` finite and `>= 0`; the value is not checked.

Errors: `UncertainError::BadStdDev` when `std_dev` is negative, infinite or NaN.

Source: a definition of the crate; no outside work.

## Measured::exact

What it calculates: a `Measured` number with `std_dev = 0`.

Equation: none.

Valid range: any value.

Errors: none.

Source: a definition of the crate; no outside work.

## Measured::value

What it calculates: the value of a `Measured` number, unchanged.

Equation: none.

Valid range: any.

Errors: none.

Source: a definition of the crate; no outside work.

## Measured::std_dev

What it calculates: the standard deviation of a `Measured` number, unchanged.

Equation: none.

Valid range: any.

Errors: none.

Source: a definition of the crate; no outside work.
