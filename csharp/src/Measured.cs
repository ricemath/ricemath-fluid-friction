using System.Globalization;

namespace RiceMath.FluidFriction;

/// <summary>A measured number: a value and its standard deviation. The standard deviation has the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. 0 is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input: the standard deviation is 0.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    /// <summary>Checks the standard deviation.</summary>
    /// <param name="name">The name of the input, for the message.</param>
    /// <exception cref="FluidFrictionException">The standard deviation is negative, infinite or NaN.</exception>
    public void Check(string name = "std_dev")
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw new FluidFrictionException(ErrorKind.BadStdDev, -1, "bad std_dev of " + name);
        }
    }
}

/// <summary>The result of a call with measured numbers.</summary>
public sealed record UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal UncertainResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>Gets a value that tells whether the output is available.</summary>
    public bool IsAvailable => Reason is null;

    /// <summary>Gets the reason why the output is unavailable, or null.</summary>
    public string? Reason { get; }

    /// <summary>Gets the value. It has the same bits as the plain result.</summary>
    /// <exception cref="FluidFrictionException">The output is unavailable.</exception>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>Gets the standard deviation of the value.</summary>
    /// <exception cref="FluidFrictionException">The output is unavailable.</exception>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>Gets the partial derivatives of the value, one for each input, in the order of the plain function.</summary>
    /// <exception cref="FluidFrictionException">The output is unavailable.</exception>
    public IReadOnlyList<double> Gradient => IsAvailable ? gradient : throw Unavailable();

    /// <summary>Gets the warnings, for example near_limit with the name of the input. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <inheritdoc/>
    public override string ToString()
    {
        string text = IsAvailable
            ? value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture)
            : "unavailable: " + Reason;
        return Warnings.Count == 0 ? text : text + " (warning: " + string.Join("; ", Warnings) + ")";
    }

    internal static void CheckLengths(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation, int n)
    {
        if (x.Length != n || stdDev.Length != n)
        {
            throw new ArgumentException("x and stdDev need " + n + " numbers each");
        }

        if (!correlation.IsEmpty && correlation.Length != n * n)
        {
            throw new ArgumentException("correlation needs " + n * n + " numbers or none");
        }
    }

    internal static UncertainResult From(int status, double value, double stdDev, int note, double[] grad, nint detail, string[] names)
    {
        if (status != 0)
        {
            throw Loader.UncertainError(status, detail, names);
        }

        var warnings = new List<string>();
        string? reason = null;
        int kind = note & 255;
        int pos = (note >> 8) - 1;
        if (kind == 1)
        {
            warnings.Add("near_limit" + (pos >= 0 && pos < names.Length ? ": " + names[pos] : string.Empty));
        }
        else if (kind == 2)
        {
            reason = Loader.Text(Native.rm_friction_note_text(note));
        }

        return new UncertainResult(value, stdDev, grad, warnings, reason);
    }

    private FluidFrictionException Unavailable() => new(ErrorKind.Unavailable, -1, "unavailable: " + Reason);
}
