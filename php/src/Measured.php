<?php

declare(strict_types=1);

namespace RiceMath\FluidFriction;

/** A measured number: a value and its standard deviation (same unit). */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** Return a number with no uncertainty. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
