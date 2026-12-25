using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.FluidFriction;

/// <summary>Finds the C library and turns status codes into exceptions.</summary>
internal static class Loader
{
    private const string Variable = "RICEMATH_FLUID_FRICTION_LIB";

    static Loader()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    /// <summary>Makes sure that the resolver is set. The call runs the static constructor.</summary>
    internal static void EnsureReady()
    {
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_fluid_friction_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_fluid_friction_capi.dylib" : "libricemath_fluid_friction_capi.so";
    }

    internal static string Text(nint pointer)
    {
        return Marshal.PtrToStringUTF8(pointer) ?? string.Empty;
    }

    internal static FluidFrictionException Error(int status)
    {
        int kind = Native.rm_friction_status_kind(status);
        int input = Native.rm_friction_status_input(status);
        string name = Text(Native.rm_friction_status_name(status));
        ErrorKind k = kind switch
        {
            1 => ErrorKind.InvalidInput,
            2 => ErrorKind.NoValue,
            3 => ErrorKind.NullPointer,
            4 => ErrorKind.Panic,
            5 => ErrorKind.UnknownError,
            6 => ErrorKind.UnknownMethod,
            _ => ErrorKind.Unknown,
        };
        return new FluidFrictionException(k, input, name);
    }

    internal static FluidFrictionException UncertainError(int status, nint detail, string[] names)
    {
        int kind = status & 255;
        int input = (status >> 8) - 1;
        if (kind < 7)
        {
            return Error(status);
        }

        string text = detail != 0 ? Text(detail) : string.Empty;
        string who = input >= 0 && input < names.Length ? " of " + names[input] : string.Empty;
        return kind switch
        {
            7 => new FluidFrictionException(ErrorKind.BadStdDev, input, "bad std_dev" + who),
            8 => new FluidFrictionException(ErrorKind.BadCorrelation, -1, "bad correlation matrix" + (text.Length > 0 ? ": " + text : string.Empty)),
            9 => new FluidFrictionException(ErrorKind.Unavailable, -1, "unavailable" + (text.Length > 0 ? ": " + text : string.Empty)),
            _ => new FluidFrictionException(ErrorKind.Unknown, input, "unknown_error"),
        };
    }

    /// <summary>The platform name of the folder <c>runtimes/&lt;name&gt;/native</c>, for example <c>linux-x64</c>.</summary>
    internal static string PlatformId()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X86 => "x86",
            _ => "x64",
        };
        return os + "-" + arch;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        string file = FileName();
        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out nint fromEnv))
        {
            return fromEnv;
        }

        string rid = PlatformId();
        string[] packaged =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", file),
            Path.Combine(AppContext.BaseDirectory, file),
        ];
        foreach (string candidate in packaged)
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(name, assembly, path, out nint fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(
            $"The C library of fluidfriction was not found. Set the environment variable {Variable} to the file {file}, or put {file} in the system library path.");
    }
}
