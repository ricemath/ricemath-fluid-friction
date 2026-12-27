<?php

declare(strict_types=1);

namespace RiceMath\FluidFriction;

/**
 * The result of a call with measured inputs.
 *
 * Read `note` after each call: 0 is nothing to report; kind 1 is near_limit; kind 2 is
 * unavailable (value and stdDev are NaN). `gradient` holds the partial derivatives (may be empty).
 */
final readonly class UncertainResult
{
    /** @param list<float> $gradient */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public array $gradient = [],
    ) {
    }

    /** Return the kind of the note: 0 none, 1 near_limit, 2 unavailable. */
    public function noteKind(): int
    {
        return $this->note & 255;
    }

    /** Return the zero-based position of the input that the note names, or -1. */
    public function noteInput(): int
    {
        return ($this->note >> 8) - 1;
    }

    /** Return the text of the note from the C library. */
    public function noteText(): string
    {
        return FluidFriction::noteText($this->note);
    }
}
