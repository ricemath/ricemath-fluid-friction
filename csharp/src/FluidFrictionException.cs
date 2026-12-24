namespace RiceMath.FluidFriction;

/// <summary>The kind of an error that the C library reports.</summary>
public enum ErrorKind
{
    /// <summary>An input is outside its range, or is not a finite number.</summary>
    InvalidInput,

    /// <summary>The formula gives no positive finite value.</summary>
    NoValue,

    /// <summary>A pointer that the binding gave to the library was null.</summary>
    NullPointer,

    /// <summary>The library caught an internal panic.</summary>
    Panic,

    /// <summary>The library reports an error that it cannot name.</summary>
    UnknownError,

    /// <summary>The method code is not known to the library.</summary>
    UnknownMethod,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation,

    /// <summary>The output is unavailable.</summary>
    Unavailable,

    /// <summary>The library returned a kind that this binding does not know.</summary>
    Unknown,
}

/// <summary>
/// Thrown when the C library rejects an input or has no value. It holds the error kind and the
/// position of the input that the library names. It never holds a status code of the C library.
/// </summary>
public sealed class FluidFrictionException : Exception
{
    /// <summary>Initializes a new instance of the <see cref="FluidFrictionException"/> class.</summary>
    /// <param name="kind">The error kind.</param>
    /// <param name="inputIndex">The zero-based position of the invalid input, or -1 when the library names none.</param>
    /// <param name="kindName">The text name that the C library gives to the kind, for example invalid_input.</param>
    public FluidFrictionException(ErrorKind kind, int inputIndex, string kindName)
        : base(kindName + (inputIndex >= 0 ? " at input " + inputIndex : string.Empty))
    {
        Kind = kind;
        InputIndex = inputIndex;
        KindName = kindName;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the invalid input, or -1 when the library names none.</summary>
    public int InputIndex { get; }

    /// <summary>Gets the text name that the C library gives to the kind.</summary>
    public string KindName { get; }
}
