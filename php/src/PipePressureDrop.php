<?php

declare(strict_types=1);

namespace RiceMath\FluidFriction;

/** The record that pipePressureDrop returns. Units: m/s, 1, 1, 1, Pa, m, Pa/m, W. */
final readonly class PipePressureDrop
{
    public const REGIME_LAMINAR = 0;
    public const REGIME_TURBULENT = 1;

    public function __construct(
        public float $velocity,
        public float $reynolds,
        public float $relativeRoughness,
        public float $frictionFactor,
        public float $pressureDrop,
        public float $headLoss,
        public float $pressureGradient,
        public float $pumpingPower,
        public int $regime,
    ) {
    }

    /** Return the record that a C struct holds. */
    public static function fromRecord(\FFI\CData $r): self
    {
        return new self(
            $r->velocity,
            $r->reynolds,
            $r->relative_roughness,
            $r->friction_factor,
            $r->pressure_drop,
            $r->head_loss,
            $r->pressure_gradient,
            $r->pumping_power,
            $r->regime,
        );
    }
}
