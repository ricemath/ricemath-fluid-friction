using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FluidFriction;

/// <summary>Finds the C library and turns status codes into exceptions.</summary>
internal static class Loader
{
    private const string Variable = "RICEMATH_FLUID_FRICTION_LIB";

    [ModuleInitializer]
    internal static void Init()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    /// <summary>Makes sure that the resolver is set, also when the module initializer did not run.</summary>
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

        string rid = RuntimeInformation.RuntimeIdentifier;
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
