using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.FluidFriction;

namespace RiceMath.FluidFriction.Tests;

/// <summary>Console tests of the C# binding. The exit code is not zero when a test fails.</summary>
public static partial class Program
{
    private static readonly double Eps64 = Math.Pow(2, -52);
    private static readonly double Eps32 = Math.Pow(2, -23);

    // The functions of the header that have no C# method, each with its reason (also named in csharp/README.md).
    private static readonly string[] NoMethod = ["status_kind", "status_input", "status_name", "pipe_pressure_drop"];

    public static int Main()
    {
        string[] names = ["Coverage", "Replay", "Errors", "Threads", "Readme", "Loader", "PlainOverloads", "UncertainReplay", "UncertainEdges"];
        Action[] tests = [Coverage, Replay, Errors, Threads, Readme, LoaderMessage, PlainOverloads, UncertainReplay, UncertainEdges];
        int failed = 0;
        for (int i = 0; i < tests.Length; i++)
        {
            try
            {
                tests[i]();
                Console.WriteLine("ok   " + names[i]);
            }
            catch (Exception e)
            {
                failed++;
                Console.WriteLine("FAIL " + names[i] + ": " + e.Message);
            }
        }

        Console.WriteLine(failed == 0 ? "all tests passed" : failed + " test(s) failed");
        return failed == 0 ? 0 : 1;
    }

    private static void That(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string s)
    {
        string[] toks = s.Split('_');
        string o = string.Empty;
        for (int i = 0; i < toks.Length; i++)
        {
            if (i > 0 && toks[i].All(char.IsDigit) && toks[i - 1].All(char.IsDigit))
            {
                o += "_";
            }

            o += char.ToUpperInvariant(toks[i][0]) + toks[i][1..];
        }

        return o;
    }

    private static string Root()
    {
        string? d = AppContext.BaseDirectory;
        while (d != null && !File.Exists(Path.Combine(d, "capi", "include", "ricemath_fluid_friction.h")))
        {
            d = Path.GetDirectoryName(d);
        }

        return d ?? throw new InvalidOperationException("repository root not found");
    }

    private static double D(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static List<string[]> Rows(string file)
    {
        string dir = Environment.GetEnvironmentVariable("RICEMATH_FIXTURES") ?? Path.Combine(Root(), "tests", "fixtures");
        return File.ReadAllLines(Path.Combine(dir, file))
            .Where(l => !l.StartsWith('#') && l.Trim().Length > 0).Skip(1)
            .Select(l => l.Split('\t')).ToList();
    }

    private static MethodInfo Find(string name, Type type, int arity)
    {
        return typeof(FluidFriction).GetMethods().FirstOrDefault(m => m.Name == name
            && m.GetParameters().Length == arity && m.GetParameters()[0].ParameterType == type)
            ?? throw new InvalidOperationException("no C# method " + name);
    }

    // Test: each function of the header has a C# method or a named reason in the page.
    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(Root(), "capi", "include", "ricemath_fluid_friction.h"));
        string readme = File.ReadAllText(Path.Combine(Root(), "csharp", "README.md"));
        MethodInfo[] methods = typeof(FluidFriction).GetMethods(BindingFlags.Public | BindingFlags.Static | BindingFlags.DeclaredOnly);
        string[] names = Regex.Matches(header, @"^(?:int32_t|double|const char \*) ?rm_friction_(\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToArray();
        int n = 0;
        foreach (string c in names)
        {
            string b = c.EndsWith("_f32", StringComparison.Ordinal) ? c[..^4] : c;
            n++;
            if (NoMethod.Contains(b))
            {
                That(readme.Contains("rm_friction_" + b, StringComparison.Ordinal), "README gives no reason for " + b);
                That(!methods.Any(x => x.Name == Pascal(b)), b + " is in the exception list but has a method");
                continue;
            }

            if ((c.EndsWith("_ratio", StringComparison.Ordinal) || c.EndsWith("_i64", StringComparison.Ordinal))
                && names.Contains(c[..c.LastIndexOf('_')]))
            {
                That(readme.Contains("`_ratio`", StringComparison.Ordinal)
                    && readme.Contains("`_i64`", StringComparison.Ordinal)
                    && readme.Contains("the forms of this language come with its own task", StringComparison.Ordinal),
                    "README does not explain the missing number forms");
                continue;
            }

            string name = Pascal(b);
            Type want = c.EndsWith("_f32", StringComparison.Ordinal) ? typeof(float) : typeof(double);
            bool has = methods.Any(x => x.Name == name && (x.GetParameters().Length == 0 || x.GetParameters().Any(p => p.ParameterType == want || p.ParameterType == typeof(Method))) && (want == typeof(double) || x.ReturnType == typeof(float)));
            That(has, "no C# method for rm_friction_" + c);
        }

        That(n > 90, "the header was not read");
    }

    private static int Friction(string file, Type type, double eps)
    {
        int n = 0;
        foreach (string[] r in Rows(file))
        {
            bool hasRe = r[1] != "-";
            bool hasEd = r[2] != "-";
            MethodInfo m = Find(Pascal(r[0]), type, (hasRe ? 1 : 0) + (hasEd ? 1 : 0));
            double[] input = hasRe && hasEd ? [D(r[1]), D(r[2])] : [D(hasRe ? r[1] : r[2])];
            object[] args = input.Select(x => type == typeof(float) ? (object)(float)x : x).ToArray();
            double? y;
            try
            {
                y = Convert.ToDouble(m.Invoke(null, args), CultureInfo.InvariantCulture);
            }
            catch (TargetInvocationException e) when (e.InnerException is FluidFrictionException x)
            {
                That(x.Kind == ErrorKind.NoValue, file + " " + r[0] + ": " + x.Message);
                y = null;
            }

            string at = file + " " + r[0] + " re=" + r[1] + " ed=" + r[2];
            if (r[4] == "-")
            {
                That(y == null, at + ": expected an error");
            }
            else
            {
                double o = D(r[4]);
                double k = D(r[7]);
                That(y != null, at + ": unexpected no value");
                That(Math.Abs(y!.Value - o) <= k * eps * Math.Abs(o), at + ": " + y + " is far from " + o);
                if (r[6] != "-")
                {
                    double x = D(r[6]);
                    That(Math.Abs(y.Value - x) <= (k * eps * Math.Abs(x)) + Math.Abs(x - o), at + ": route X " + y);
                }
            }

            n++;
        }

        return n;
    }

    private static int Pressure(string file, bool f32)
    {
        double eps = f32 ? Eps32 : Eps64;
        int n = 0;
        foreach (string[] r in Rows(file))
        {
            double dp = D(r[9]);
            double x = D(r[11]);
            double k = D(r[12]);
            double[] v = r.Select(s => s == "-" ? 0 : D(s)).ToArray();
            double a = f32
                ? FluidFriction.OnePhaseDp((float)v[0], (float)v[1], (float)v[2], (float)v[3], (float)v[4], (float)v[5])
                : FluidFriction.OnePhaseDp(v[0], v[1], v[2], v[3], v[4], v[5]);
            double b = f32
                ? FluidFriction.DarcyWeisbach((float)v[8], (float)v[5], (float)v[3], (float)v[1], (float)v[6])
                : FluidFriction.DarcyWeisbach(v[8], v[5], v[3], v[1], v[6]);
            foreach (double y in new[] { a, b })
            {
                That(Math.Abs(y - dp) <= k * eps * Math.Abs(dp), file + " row " + n + ": " + y + " vs " + dp);
                That(Math.Abs(y - x) <= (k * eps * Math.Abs(x)) + Math.Abs(x - dp), file + " row " + n + " X: " + y);
            }

            n++;
        }

        return n;
    }

    // Test: each result agrees with the fixture at the tolerance of the other bindings.
    private static void Replay()
    {
        int a = Friction("friction.tsv", typeof(double), Eps64);
        int b = Friction("friction_f32.tsv", typeof(float), Eps32);
        int c = Pressure("pressure.tsv", false);
        int e = Pressure("pressure_f32.tsv", true);
        That(a > 4000 && b > 4000 && c > 100 && e > 100, "too few rows");
        That(Math.Abs(FluidFriction.FrictionFactorWith(Method.Moody, 1e5, 1e-4) - FluidFriction.Moody(1e5, 1e-4)) == 0, "dispatcher differs");
        That(FluidFriction.MethodCount() == 34, "method count");
        That(FluidFriction.MethodName(Method.Colebrook) == "colebrook", "method name");
        That(FluidFriction.LaminarTransitionPipe() == 2040.0, "transition");
        That(FluidFriction.Version().Length > 0, "version");
    }

    // Test: bad input gives an exception with kind and fields, and the process goes on.
    private static void Errors()
    {
        FluidFrictionException e = Assert(() => FluidFriction.Colebrook(-1.0, 0.0));
        That(e.Kind == ErrorKind.InvalidInput && e.InputIndex == 0 && e.KindName == "invalid_input", "colebrook re: " + e.Message);
        e = Assert(() => FluidFriction.Colebrook(1e5, -1.0));
        That(e.Kind == ErrorKind.InvalidInput && e.InputIndex == 1, "colebrook ed");
        e = Assert(() => FluidFriction.Colebrook(double.NaN, 0.0));
        That(e.Kind == ErrorKind.InvalidInput, "nan");
        e = Assert(() => FluidFriction.FrictionFactorWith((Method)999, 1e5, 0.0));
        That(e.Kind == ErrorKind.UnknownMethod, "unknown method " + e.Kind);
        e = Assert(() => FluidFriction.Colebrook(-1f, 0f));
        That(e.Kind == ErrorKind.InvalidInput && e.InputIndex == 0, "f32");
        That(Math.Abs(FluidFriction.Laminar(64.0) - 1.0) < 1e-12, "the process goes on after an error");
    }

    private static FluidFrictionException Assert(Func<double> f)
    {
        try
        {
            f();
        }
        catch (FluidFrictionException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    // Test: 4 threads give the same result as one thread.
    private static void Threads()
    {
        double expect = FluidFriction.Colebrook(1e5, 1e-4);
        double[] got = new double[4];
        Thread[] ts = new Thread[4];
        for (int i = 0; i < 4; i++)
        {
            int k = i;
            ts[i] = new Thread(() =>
            {
                double last = 0;
                for (int j = 0; j < 20000; j++)
                {
                    last = FluidFriction.Colebrook(1e5, 1e-4);
                }

                got[k] = last;
            });
            ts[i].Start();
        }

        foreach (Thread t in ts)
        {
            t.Join();
        }

        That(got.All(g => g == expect), "threads differ");
    }

    // Test: the page has an example with output, an error example and a section for each method.
    private static void Readme()
    {
        string readme = File.ReadAllText(Path.Combine(Root(), "csharp", "README.md"));
        That(readme.Contains("## Example", StringComparison.Ordinal) && readme.Contains("Output:", StringComparison.Ordinal), "no example with output");
        That(readme.Contains("## Errors", StringComparison.Ordinal), "no error section");
        That(readme.Contains("<!-- user-page -->", StringComparison.Ordinal), "no user-page mark");
        foreach (MethodInfo m in typeof(FluidFriction).GetMethods(BindingFlags.Public | BindingFlags.Static | BindingFlags.DeclaredOnly).Select(x => x.Name).Distinct().Select(n => typeof(FluidFriction).GetMethods().First(x => x.Name == n)))
        {
            That(Regex.IsMatch(readme, "^### " + m.Name + @"\s*$", RegexOptions.Multiline), "README has no section for " + m.Name);
        }
    }

    // Test: the loader message names the variable and the file.
    private static void LoaderMessage()
    {
        string src = File.ReadAllText(Path.Combine(Root(), "csharp", "src", "Loader.cs"));
        That(src.Contains("RICEMATH_FLUID_FRICTION_LIB", StringComparison.Ordinal) && src.Contains("{file}", StringComparison.Ordinal), "message");
    }
}
