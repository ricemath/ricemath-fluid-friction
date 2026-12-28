<?php

declare(strict_types=1);

namespace RiceMath\FluidFriction;

/** The one exception of the package. It holds the fields of the C error detail. */
final class FluidFrictionException extends \RuntimeException
{
    /**
     * @param ErrorKind $kind the kind of the error
     * @param int $inputIndex the zero-based position of the invalid input, or -1 when none
     * @param string $kindName the text name that the C library gives to the kind
     * @param string|null $detail the detail text of the library (for example std_dev), or null
     */
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $inputIndex,
        public readonly string $kindName,
        public readonly ?string $detail = null,
    ) {
        parent::__construct(
            $kindName
            . ($inputIndex >= 0 ? ' at input ' . $inputIndex : '')
            . ($detail !== null ? ': ' . $detail : '')
        );
    }
}
