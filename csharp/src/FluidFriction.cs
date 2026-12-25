namespace RiceMath.FluidFriction;

/// <summary>Friction factors and pressure drop of single-phase pipe flow.</summary>
public static partial class FluidFriction
{
    /// <summary>Returns the version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version()
    {
        Loader.EnsureReady();
        return Loader.Text(Native.rm_friction_version());
    }

    /// <summary>Returns the number of methods that the C library has.</summary>
    /// <returns>The number of methods.</returns>
    public static int MethodCount()
    {
        Loader.EnsureReady();
        return Native.rm_friction_method_count();
    }

    /// <summary>Returns the short text name of a method.</summary>
    /// <param name="method">The method.</param>
    /// <returns>The name, for example moody.</returns>
    public static string MethodName(Method method)
    {
        Loader.EnsureReady();
        return Loader.Text(Native.rm_friction_method_name((int)method));
    }

    /// <summary>Returns the Reynolds number below which the flow in a round pipe counts as laminar.</summary>
    /// <returns>The number 2040.</returns>
    public static double LaminarTransitionPipe()
    {
        Loader.EnsureReady();
        return Native.rm_friction_laminar_transition_pipe();
    }

    /// <summary>Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Colebrook(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_colebrook(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Colebrook(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_colebrook_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow. It is almost as exact as <c>colebrook</c> and it is faster. It is the best choice for most work.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Clamond(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_clamond(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow. It is almost as exact as <c>colebrook</c> and it is faster. It is the best choice for most work.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Clamond(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_clamond_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Moody(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_moody(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Moody(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_moody_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Alshul1952(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_alshul_1952(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Alshul1952(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_alshul_1952_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Wood1966(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_wood_1966(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Wood1966(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_wood_1966_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Churchill1973(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_churchill_1973(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Churchill1973(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_churchill_1973_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Eck1973(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_eck_1973(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Eck1973(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_eck_1973_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Jain1976(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_jain_1976(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Jain1976(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_jain_1976_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double SwameeJain1976(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_swamee_jain_1976(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float SwameeJain1976(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_swamee_jain_1976_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Churchill1977(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_churchill_1977(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Churchill1977(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_churchill_1977_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Chen1979(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_chen_1979(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Chen1979(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_chen_1979_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Round1980(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_round_1980(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Round1980(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_round_1980_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Shacham1980(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_shacham_1980(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Shacham1980(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_shacham_1980_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Barr1981(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_barr_1981(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Barr1981(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_barr_1981_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double ZigrangSylvester1(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_zigrang_sylvester_1(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float ZigrangSylvester1(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_zigrang_sylvester_1_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double ZigrangSylvester2(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_zigrang_sylvester_2(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float ZigrangSylvester2(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_zigrang_sylvester_2_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Haaland(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_haaland(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Haaland(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_haaland_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Serghides1(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_serghides_1(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Serghides1(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_serghides_1_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Serghides2(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_serghides_2(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Serghides2(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_serghides_2_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Tsal1989(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_tsal_1989(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Tsal1989(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_tsal_1989_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Manadilli1997(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_manadilli_1997(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Manadilli1997(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_manadilli_1997_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Romeo2002(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_romeo_2002(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Romeo2002(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_romeo_2002_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double SonnadGoudar2006(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_sonnad_goudar_2006(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float SonnadGoudar2006(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_sonnad_goudar_2006_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double RaoKumar2007(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_rao_kumar_2007(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float RaoKumar2007(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_rao_kumar_2007_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Buzzelli2008(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_buzzelli_2008(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Buzzelli2008(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_buzzelli_2008_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double AvciKaragoz2009(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_avci_karagoz_2009(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float AvciKaragoz2009(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_avci_karagoz_2009_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Papaevangelo2010(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_papaevangelo_2010(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Papaevangelo2010(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_papaevangelo_2010_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Brkic2011_1(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_brkic_2011_1(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Brkic2011_1(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_brkic_2011_1_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Brkic2011_2(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_brkic_2011_2(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Brkic2011_2(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_brkic_2011_2_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Fang2011(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_fang_2011(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Fang2011(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_fang_2011_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.</summary>
    /// <param name="re">The input re.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Laminar(double re)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_laminar(re, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.</summary>
    /// <param name="re">The input re.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Laminar(float re)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_laminar_f32(re, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.</summary>
    /// <param name="re">The input re.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double Blasius(double re)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_blasius(re, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.</summary>
    /// <param name="re">The input re.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float Blasius(float re)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_blasius_f32(re, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than <c>blasius</c>.</summary>
    /// <param name="re">The input re.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double PrandtlVonKarmanNikuradse(double re)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_prandtl_von_karman_nikuradse(re, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than <c>blasius</c>.</summary>
    /// <param name="re">The input re.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float PrandtlVonKarmanNikuradse(float re)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_prandtl_von_karman_nikuradse_f32(re, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.</summary>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double VonKarman(double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_von_karman(ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.</summary>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float VonKarman(float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_von_karman_f32(ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double FrictionFactor(double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_friction_factor(re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.</summary>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float FrictionFactor(float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_friction_factor_f32(re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.</summary>
    /// <param name="method">The input method.</param>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double FrictionFactorWith(Method method, double re, double ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_friction_factor_with((int)method, re, ed, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.</summary>
    /// <param name="method">The input method.</param>
    /// <param name="re">The input re.</param>
    /// <param name="ed">The input ed.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float FrictionFactorWith(Method method, float re, float ed)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_friction_factor_with_f32((int)method, re, ed, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.</summary>
    /// <param name="fd">The input fd.</param>
    /// <param name="l">The input l.</param>
    /// <param name="d">The input d.</param>
    /// <param name="rho">The input rho.</param>
    /// <param name="v">The input v.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double DarcyWeisbach(double fd, double l, double d, double rho, double v)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_darcy_weisbach(fd, l, d, rho, v, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.</summary>
    /// <param name="fd">The input fd.</param>
    /// <param name="l">The input l.</param>
    /// <param name="d">The input d.</param>
    /// <param name="rho">The input rho.</param>
    /// <param name="v">The input v.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float DarcyWeisbach(float fd, float l, float d, float rho, float v)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_darcy_weisbach_f32(fd, l, d, rho, v, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.</summary>
    /// <param name="m">The input m.</param>
    /// <param name="rho">The input rho.</param>
    /// <param name="mu">The input mu.</param>
    /// <param name="d">The input d.</param>
    /// <param name="roughness">The input roughness.</param>
    /// <param name="l">The input l.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double OnePhaseDp(double m, double rho, double mu, double d, double roughness, double l)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_one_phase_dp(m, rho, mu, d, roughness, l, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.</summary>
    /// <param name="m">The input m.</param>
    /// <param name="rho">The input rho.</param>
    /// <param name="mu">The input mu.</param>
    /// <param name="d">The input d.</param>
    /// <param name="roughness">The input roughness.</param>
    /// <param name="l">The input l.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float OnePhaseDp(float m, float rho, float mu, float d, float roughness, float l)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_one_phase_dp_f32(m, rho, mu, d, roughness, l, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.</summary>
    /// <param name="aspect_ratio">The input aspect_ratio.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double RectangularLaminarProduct(double aspect_ratio)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_rectangular_laminar_product(aspect_ratio, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.</summary>
    /// <param name="aspect_ratio">The input aspect_ratio.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float RectangularLaminarProduct(float aspect_ratio)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_rectangular_laminar_product_f32(aspect_ratio, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.</summary>
    /// <param name="radius_ratio">The input radius_ratio.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double AnnularLaminarProduct(double radius_ratio)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_annular_laminar_product(radius_ratio, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.</summary>
    /// <param name="radius_ratio">The input radius_ratio.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float AnnularLaminarProduct(float radius_ratio)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_annular_laminar_product_f32(radius_ratio, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Turns the width and height of a rectangular duct into its hydraulic diameter.</summary>
    /// <param name="width">The input width.</param>
    /// <param name="height">The input height.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double RectangularHydraulicDiameter(double width, double height)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_rectangular_hydraulic_diameter(width, height, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Turns the width and height of a rectangular duct into its hydraulic diameter.</summary>
    /// <param name="width">The input width.</param>
    /// <param name="height">The input height.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float RectangularHydraulicDiameter(float width, float height)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_rectangular_hydraulic_diameter_f32(width, height, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Gives the hydraulic diameter of the space between concentric round walls.</summary>
    /// <param name="inner_radius">The input inner_radius.</param>
    /// <param name="outer_radius">The input outer_radius.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static double AnnularHydraulicDiameter(double inner_radius, double outer_radius)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_annular_hydraulic_diameter(inner_radius, outer_radius, out double result);
        return status == 0 ? result : throw Loader.Error(status);
    }

    /// <summary>Gives the hydraulic diameter of the space between concentric round walls.</summary>
    /// <param name="inner_radius">The input inner_radius.</param>
    /// <param name="outer_radius">The input outer_radius.</param>
    /// <returns>The result.</returns>
    /// <exception cref="FluidFrictionException">The library rejects an input or has no value.</exception>
    public static float AnnularHydraulicDiameter(float inner_radius, float outer_radius)
    {
        Loader.EnsureReady();
        int status = Native.rm_friction_annular_hydraulic_diameter_f32(inner_radius, outer_radius, out float result);
        return status == 0 ? result : throw Loader.Error(status);
    }
}
