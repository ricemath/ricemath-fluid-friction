using System.Globalization;
using System.Reflection;
using RiceMath.FluidFriction;

namespace RiceMath.FluidFriction.Tests;

public static partial class Program
{
    // Test: plain calls with double and float arguments compile without a cast and keep their result type.
    private static void PlainOverloads()
    {
        double a = 1e5;
        double b = 1e-4;
        float c = 1e5f;
        float d = 1e-4f;
        var r1 = FluidFriction.Colebrook(a, b);
        var r2 = FluidFriction.Colebrook(1e5, 1e-4);
        var r3 = FluidFriction.Colebrook(c, d);
        var r4 = FluidFriction.Colebrook(1e5f, 1e-4f);
        var r5 = FluidFriction.Laminar(1000.0);
        var r6 = FluidFriction.Laminar(1000f);
        var r7 = FluidFriction.FrictionFactorWith(Method.Moody, a, b);
        var r8 = FluidFriction.FrictionFactorWith(Method.Moody, c, d);
        That(TypeOf(r1) == typeof(double) && TypeOf(r3) == typeof(float) && TypeOf(r5) == typeof(double)
            && TypeOf(r6) == typeof(float) && TypeOf(r7) == typeof(double) && TypeOf(r8) == typeof(float), "result types changed");
        That(BitConverter.DoubleToInt64Bits(r1) == BitConverter.DoubleToInt64Bits(r2), "double calls differ");
        That(BitConverter.SingleToInt32Bits(r3) == BitConverter.SingleToInt32Bits(r4), "float calls differ");
    }

    // Test: the rows of tests/data/uncertain_reference.tsv agree with the Measured overloads.
    private static void UncertainReplay()
    {
        string file = Path.Combine(Root(), "tests", "data", "uncertain_reference.tsv");
        int replayed = 0;
        foreach (string line in File.ReadAllLines(file).Where(l => !l.StartsWith('#')).Skip(1))
        {
            string[] f = line.Split('\t');
            string name = Pascal(f[0]);
            bool hasX1 = f[1] != "-";
            bool hasX2 = f[2] != "-";
            int arity = (hasX1 ? 1 : 0) + (hasX2 ? 1 : 0);
            MethodInfo? m = typeof(FluidFriction).GetMethods().FirstOrDefault(x => x.Name == name
                && x.ReturnType == typeof(UncertainResult) && x.GetParameters().Length == arity);
            if (m is null)
            {
                That(f[0].EndsWith("_product", StringComparison.Ordinal), "no Measured overload for " + f[0]);
                continue;
            }

            double[] x = new[] { f[1], f[2] }.Where(s => s != "-").Select(D).ToArray();
            object[] args = x.Select(v => (object)Measured.Exact(v)).ToArray();
            var u = (UncertainResult)m.Invoke(null, args)!;
            double plain = Convert.ToDouble(typeof(FluidFriction).GetMethods().First(p => p.Name == name
                && p.ReturnType == typeof(double) && p.GetParameters().Length == arity)
                .Invoke(null, x.Select(v => (object)v).ToArray()), CultureInfo.InvariantCulture);
            That(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(plain), f[0] + ": value bits differ");
            That(u.StdDev == 0.0, f[0] + ": exact inputs must give std_dev 0");
            That(Close(u.Value, D(f[3])), f[0] + " " + line + ": value");
            double[] want = (hasX1 ? [D(f[4])] : Array.Empty<double>()).Concat(hasX2 ? [D(f[5])] : Array.Empty<double>()).ToArray();
            // Slopes: 1e-6 relative; the C library gives some slopes at ed = 0 to about 7 digits.
            That(u.Gradient.Count == want.Length, f[0] + ": gradient length");
            for (int i = 0; i < want.Length; i++)
            {
                That(Math.Abs(u.Gradient[i] - want[i]) <= 1e-6 * Math.Abs(want[i]) + 1e-30, f[0] + " " + line + ": slope " + i + " got " + u.Gradient[i].ToString("R", CultureInfo.InvariantCulture));
            }

            // The standard deviation follows the gradient for independent inputs.
            double[] s = x.Select(v => Math.Abs(v) * 1e-6).ToArray();
            var w = (UncertainResult)m.Invoke(null, x.Select((v, i) => (object)new Measured(v, s[i])).ToArray())!;
            if (w.IsAvailable && w.Warnings.Count == 0)
            {
                double var = 0;
                for (int i = 0; i < want.Length; i++)
                {
                    var += want[i] * want[i] * s[i] * s[i];
                }

                That(Math.Abs(w.StdDev - Math.Sqrt(var)) <= 1e-6 * Math.Sqrt(var) + 1e-30, f[0] + ": std_dev");
            }

            replayed++;
        }

        That(replayed > 80, "too few rows replayed: " + replayed);
    }

    private static Type TypeOf<T>(T value) => typeof(T);

    private static bool Close(double a, double b) => Math.Abs(a - b) <= 1e-9 * Math.Abs(b) + 1e-30;

    // Test: warnings, errors, correlation and the lower-level call.
    private static void UncertainEdges()
    {
        var plain = FluidFriction.Colebrook(1e5, 1e-4);
        var u = FluidFriction.Colebrook(new Measured(1e5, 1e3), new Measured(1e-4, 1e-5));
        That(u.Value == plain && u.StdDev > 0 && u.Warnings.Count == 0, "uncertain colebrook");
        That(u.ToString() == ReadmeUncertainLine(), "ToString differs from the README: " + u);

        var near = FluidFriction.Colebrook(new Measured(1e5, 1e3), new Measured(1e-6, 1e-6));
        That(near.Warnings.Any(x => x.StartsWith("near_limit", StringComparison.Ordinal) && x.Contains("ed", StringComparison.Ordinal)), "no near_limit: " + near);
        That(near.ToString().Contains("warning", StringComparison.Ordinal), "ToString shows no warning");

        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                FluidFriction.Colebrook(new Measured(1e5, bad), Measured.Exact(1e-4));
                That(false, "bad std_dev accepted");
            }
            catch (FluidFrictionException e)
            {
                That(e.Kind == ErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "kind " + e.Kind);
            }
        }

        try
        {
            FluidFriction.Colebrook(Measured.Exact(-1.0), Measured.Exact(0.0));
            That(false, "bad input accepted");
        }
        catch (FluidFrictionException e)
        {
            That(e.Kind == ErrorKind.InvalidInput, "plain error kind " + e.Kind);
        }

        double[] x = [1e5, 1e-4];
        double[] s = [1e3, 1e-5];
        var indep = Propagation.ColebrookPropagate(x, s, default);
        var ident = Propagation.ColebrookPropagate(x, s, new double[] { 1, 0, 0, 1 });
        That(indep.StdDev == ident.StdDev && indep.Value == u.Value && indep.StdDev == u.StdDev, "identity matrix");
        var linked = Propagation.ColebrookPropagate(x, s, new double[] { 1, 1, 1, 1 });
        double g0 = indep.Gradient[0] * s[0];
        double g1 = indep.Gradient[1] * s[1];
        That(Math.Abs(linked.StdDev - Math.Abs(g0 + g1)) <= 1e-9 * Math.Abs(g0 + g1), "full correlation");
        try
        {
            Propagation.ColebrookPropagate(x, s, new double[] { 1, 2, 2, 1 });
            That(false, "bad matrix accepted");
        }
        catch (FluidFrictionException e)
        {
            That(e.Kind == ErrorKind.BadCorrelation, "matrix kind " + e.Kind);
        }

        try
        {
            Propagation.ColebrookPropagate(x, new double[] { 1 }, default);
            That(false, "short array accepted");
        }
        catch (ArgumentException)
        {
        }
    }

    private static string ReadmeUncertainLine()
    {
        string readme = File.ReadAllText(Path.Combine(Root(), "csharp", "README.md"));
        var m = System.Text.RegularExpressions.Regex.Match(readme, @"^uncertain: (.+)$", System.Text.RegularExpressions.RegexOptions.Multiline);
        That(m.Success, "README has no uncertain output line");
        return m.Groups[1].Value;
    }
}
