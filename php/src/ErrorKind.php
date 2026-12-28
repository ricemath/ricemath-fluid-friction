<?php

declare(strict_types=1);

namespace RiceMath\FluidFriction;

/** The kind of an error. The numbers are the status kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case UnknownMethod = 6;
    case BadStdDev = 7;
    case BadCorrelation = 8;
    case Unavailable = 9;
    case Unknown = 0;
    case LibraryNotFound = -1;

    /** Return the kind for a code of the C library; an unlisted code is Unknown. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code) ?? self::Unknown;
    }
}
