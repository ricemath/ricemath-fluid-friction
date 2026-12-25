package com.ricemath.fluidfriction;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;

/**
 * Darcy friction factors and single phase pipe pressure drop. Every method calls the C library
 * {@code ricemath_fluid_friction_capi}. Each call uses its own confined arena and keeps no memory.
 * The methods are safe to call from more than one thread. Lengths are in m, mass flow in kg/s,
 * density in kg/m3, viscosity in Pa s, speed in m/s and pressure drop in Pa. Friction factors have no unit.
 */
public final class FluidFriction {
    private static final MethodHandle H_COLEBROOK = NativeLib.handle("rm_friction_colebrook", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_COLEBROOK_F32 = NativeLib.handle("rm_friction_colebrook_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_CLAMOND = NativeLib.handle("rm_friction_clamond", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_CLAMOND_F32 = NativeLib.handle("rm_friction_clamond_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_MOODY = NativeLib.handle("rm_friction_moody", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_MOODY_F32 = NativeLib.handle("rm_friction_moody_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ALSHUL_1952 = NativeLib.handle("rm_friction_alshul_1952", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ALSHUL_1952_F32 = NativeLib.handle("rm_friction_alshul_1952_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_WOOD_1966 = NativeLib.handle("rm_friction_wood_1966", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_WOOD_1966_F32 = NativeLib.handle("rm_friction_wood_1966_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_CHURCHILL_1973 = NativeLib.handle("rm_friction_churchill_1973", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_CHURCHILL_1973_F32 = NativeLib.handle("rm_friction_churchill_1973_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ECK_1973 = NativeLib.handle("rm_friction_eck_1973", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ECK_1973_F32 = NativeLib.handle("rm_friction_eck_1973_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_JAIN_1976 = NativeLib.handle("rm_friction_jain_1976", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_JAIN_1976_F32 = NativeLib.handle("rm_friction_jain_1976_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_SWAMEE_JAIN_1976 = NativeLib.handle("rm_friction_swamee_jain_1976", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_SWAMEE_JAIN_1976_F32 = NativeLib.handle("rm_friction_swamee_jain_1976_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_CHURCHILL_1977 = NativeLib.handle("rm_friction_churchill_1977", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_CHURCHILL_1977_F32 = NativeLib.handle("rm_friction_churchill_1977_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_CHEN_1979 = NativeLib.handle("rm_friction_chen_1979", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_CHEN_1979_F32 = NativeLib.handle("rm_friction_chen_1979_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ROUND_1980 = NativeLib.handle("rm_friction_round_1980", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ROUND_1980_F32 = NativeLib.handle("rm_friction_round_1980_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_SHACHAM_1980 = NativeLib.handle("rm_friction_shacham_1980", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_SHACHAM_1980_F32 = NativeLib.handle("rm_friction_shacham_1980_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_BARR_1981 = NativeLib.handle("rm_friction_barr_1981", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_BARR_1981_F32 = NativeLib.handle("rm_friction_barr_1981_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ZIGRANG_SYLVESTER_1 = NativeLib.handle("rm_friction_zigrang_sylvester_1", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ZIGRANG_SYLVESTER_1_F32 = NativeLib.handle("rm_friction_zigrang_sylvester_1_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ZIGRANG_SYLVESTER_2 = NativeLib.handle("rm_friction_zigrang_sylvester_2", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ZIGRANG_SYLVESTER_2_F32 = NativeLib.handle("rm_friction_zigrang_sylvester_2_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_HAALAND = NativeLib.handle("rm_friction_haaland", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_HAALAND_F32 = NativeLib.handle("rm_friction_haaland_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_SERGHIDES_1 = NativeLib.handle("rm_friction_serghides_1", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_SERGHIDES_1_F32 = NativeLib.handle("rm_friction_serghides_1_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_SERGHIDES_2 = NativeLib.handle("rm_friction_serghides_2", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_SERGHIDES_2_F32 = NativeLib.handle("rm_friction_serghides_2_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_TSAL_1989 = NativeLib.handle("rm_friction_tsal_1989", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_TSAL_1989_F32 = NativeLib.handle("rm_friction_tsal_1989_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_MANADILLI_1997 = NativeLib.handle("rm_friction_manadilli_1997", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_MANADILLI_1997_F32 = NativeLib.handle("rm_friction_manadilli_1997_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ROMEO_2002 = NativeLib.handle("rm_friction_romeo_2002", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ROMEO_2002_F32 = NativeLib.handle("rm_friction_romeo_2002_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_SONNAD_GOUDAR_2006 = NativeLib.handle("rm_friction_sonnad_goudar_2006", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_SONNAD_GOUDAR_2006_F32 = NativeLib.handle("rm_friction_sonnad_goudar_2006_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_RAO_KUMAR_2007 = NativeLib.handle("rm_friction_rao_kumar_2007", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_RAO_KUMAR_2007_F32 = NativeLib.handle("rm_friction_rao_kumar_2007_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_BUZZELLI_2008 = NativeLib.handle("rm_friction_buzzelli_2008", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_BUZZELLI_2008_F32 = NativeLib.handle("rm_friction_buzzelli_2008_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_AVCI_KARAGOZ_2009 = NativeLib.handle("rm_friction_avci_karagoz_2009", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_AVCI_KARAGOZ_2009_F32 = NativeLib.handle("rm_friction_avci_karagoz_2009_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_PAPAEVANGELO_2010 = NativeLib.handle("rm_friction_papaevangelo_2010", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_PAPAEVANGELO_2010_F32 = NativeLib.handle("rm_friction_papaevangelo_2010_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_BRKIC_2011_1 = NativeLib.handle("rm_friction_brkic_2011_1", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_BRKIC_2011_1_F32 = NativeLib.handle("rm_friction_brkic_2011_1_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_BRKIC_2011_2 = NativeLib.handle("rm_friction_brkic_2011_2", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_BRKIC_2011_2_F32 = NativeLib.handle("rm_friction_brkic_2011_2_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_FANG_2011 = NativeLib.handle("rm_friction_fang_2011", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_FANG_2011_F32 = NativeLib.handle("rm_friction_fang_2011_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_LAMINAR = NativeLib.handle("rm_friction_laminar", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_LAMINAR_F32 = NativeLib.handle("rm_friction_laminar_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_BLASIUS = NativeLib.handle("rm_friction_blasius", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_BLASIUS_F32 = NativeLib.handle("rm_friction_blasius_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_PRANDTL_VON_KARMAN_NIKURADSE = NativeLib.handle("rm_friction_prandtl_von_karman_nikuradse", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_PRANDTL_VON_KARMAN_NIKURADSE_F32 = NativeLib.handle("rm_friction_prandtl_von_karman_nikuradse_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_VON_KARMAN = NativeLib.handle("rm_friction_von_karman", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_VON_KARMAN_F32 = NativeLib.handle("rm_friction_von_karman_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_FRICTION_FACTOR = NativeLib.handle("rm_friction_friction_factor", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_FRICTION_FACTOR_F32 = NativeLib.handle("rm_friction_friction_factor_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_FRICTION_FACTOR_WITH = NativeLib.handle("rm_friction_friction_factor_with", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_FRICTION_FACTOR_WITH_F32 = NativeLib.handle("rm_friction_friction_factor_with_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_DARCY_WEISBACH = NativeLib.handle("rm_friction_darcy_weisbach", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_DARCY_WEISBACH_F32 = NativeLib.handle("rm_friction_darcy_weisbach_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ONE_PHASE_DP = NativeLib.handle("rm_friction_one_phase_dp", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ONE_PHASE_DP_F32 = NativeLib.handle("rm_friction_one_phase_dp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_RECTANGULAR_LAMINAR_PRODUCT = NativeLib.handle("rm_friction_rectangular_laminar_product", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_RECTANGULAR_LAMINAR_PRODUCT_F32 = NativeLib.handle("rm_friction_rectangular_laminar_product_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ANNULAR_LAMINAR_PRODUCT = NativeLib.handle("rm_friction_annular_laminar_product", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ANNULAR_LAMINAR_PRODUCT_F32 = NativeLib.handle("rm_friction_annular_laminar_product_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_RECTANGULAR_HYDRAULIC_DIAMETER = NativeLib.handle("rm_friction_rectangular_hydraulic_diameter", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_RECTANGULAR_HYDRAULIC_DIAMETER_F32 = NativeLib.handle("rm_friction_rectangular_hydraulic_diameter_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
    private static final MethodHandle H_ANNULAR_HYDRAULIC_DIAMETER = NativeLib.handle("rm_friction_annular_hydraulic_diameter", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
    private static final MethodHandle H_ANNULAR_HYDRAULIC_DIAMETER_F32 = NativeLib.handle("rm_friction_annular_hydraulic_diameter_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));

    private FluidFriction() {
    }

    /**
     * Returns the version text of the C library.
     *
     * @return the version
     */
    public static String version() {
        return NativeLib.string(NativeLib.handle("rm_friction_version", FunctionDescriptor.of(ValueLayout.ADDRESS)), null);
    }

    /**
     * Returns the number of methods that the C library has.
     *
     * @return the number of methods
     */
    public static int methodCount() {
        try {
            return (int) COUNT.invokeExact();
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    /**
     * Returns the short text name of a method.
     *
     * @param method the method
     * @return the name, for example {@code moody}
     */
    public static String methodName(Method method) {
        return NativeLib.string(NAME, method.code());
    }

    /**
     * Returns the Reynolds number below which the flow in a round pipe counts as laminar.
     *
     * @return 2040
     */
    public static double laminarTransitionPipe() {
        try {
            return (double) TRANSITION.invokeExact();
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static final MethodHandle COUNT =
        NativeLib.handle("rm_friction_method_count", FunctionDescriptor.of(ValueLayout.JAVA_INT));
    private static final MethodHandle NAME =
        NativeLib.handle("rm_friction_method_name", FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT));
    private static final MethodHandle TRANSITION =
        NativeLib.handle("rm_friction_laminar_transition_pipe", FunctionDescriptor.of(ValueLayout.JAVA_DOUBLE));

    /**
     * Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double colebrook(double re, double ed) {
        return callDouble(H_COLEBROOK, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float colebrook(float re, float ed) {
        return callFloat(H_COLEBROOK_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow. It is almost as exact as colebrook and it is faster. It is the best choice for most work.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double clamond(double re, double ed) {
        return callDouble(H_CLAMOND, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow. It is almost as exact as colebrook and it is faster. It is the best choice for most work.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float clamond(float re, float ed) {
        return callFloat(H_CLAMOND_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double moody(double re, double ed) {
        return callDouble(H_MOODY, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float moody(float re, float ed) {
        return callFloat(H_MOODY_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double alshul1952(double re, double ed) {
        return callDouble(H_ALSHUL_1952, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float alshul1952(float re, float ed) {
        return callFloat(H_ALSHUL_1952_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double wood1966(double re, double ed) {
        return callDouble(H_WOOD_1966, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float wood1966(float re, float ed) {
        return callFloat(H_WOOD_1966_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double churchill1973(double re, double ed) {
        return callDouble(H_CHURCHILL_1973, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float churchill1973(float re, float ed) {
        return callFloat(H_CHURCHILL_1973_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double eck1973(double re, double ed) {
        return callDouble(H_ECK_1973, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float eck1973(float re, float ed) {
        return callFloat(H_ECK_1973_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double jain1976(double re, double ed) {
        return callDouble(H_JAIN_1976, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float jain1976(float re, float ed) {
        return callFloat(H_JAIN_1976_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double swameeJain1976(double re, double ed) {
        return callDouble(H_SWAMEE_JAIN_1976, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float swameeJain1976(float re, float ed) {
        return callFloat(H_SWAMEE_JAIN_1976_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double churchill1977(double re, double ed) {
        return callDouble(H_CHURCHILL_1977, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float churchill1977(float re, float ed) {
        return callFloat(H_CHURCHILL_1977_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double chen1979(double re, double ed) {
        return callDouble(H_CHEN_1979, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float chen1979(float re, float ed) {
        return callFloat(H_CHEN_1979_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double round1980(double re, double ed) {
        return callDouble(H_ROUND_1980, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float round1980(float re, float ed) {
        return callFloat(H_ROUND_1980_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double shacham1980(double re, double ed) {
        return callDouble(H_SHACHAM_1980, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float shacham1980(float re, float ed) {
        return callFloat(H_SHACHAM_1980_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double barr1981(double re, double ed) {
        return callDouble(H_BARR_1981, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float barr1981(float re, float ed) {
        return callFloat(H_BARR_1981_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double zigrangSylvester1(double re, double ed) {
        return callDouble(H_ZIGRANG_SYLVESTER_1, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float zigrangSylvester1(float re, float ed) {
        return callFloat(H_ZIGRANG_SYLVESTER_1_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double zigrangSylvester2(double re, double ed) {
        return callDouble(H_ZIGRANG_SYLVESTER_2, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float zigrangSylvester2(float re, float ed) {
        return callFloat(H_ZIGRANG_SYLVESTER_2_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double haaland(double re, double ed) {
        return callDouble(H_HAALAND, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float haaland(float re, float ed) {
        return callFloat(H_HAALAND_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double serghides1(double re, double ed) {
        return callDouble(H_SERGHIDES_1, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float serghides1(float re, float ed) {
        return callFloat(H_SERGHIDES_1_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double serghides2(double re, double ed) {
        return callDouble(H_SERGHIDES_2, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float serghides2(float re, float ed) {
        return callFloat(H_SERGHIDES_2_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double tsal1989(double re, double ed) {
        return callDouble(H_TSAL_1989, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float tsal1989(float re, float ed) {
        return callFloat(H_TSAL_1989_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double manadilli1997(double re, double ed) {
        return callDouble(H_MANADILLI_1997, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float manadilli1997(float re, float ed) {
        return callFloat(H_MANADILLI_1997_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double romeo2002(double re, double ed) {
        return callDouble(H_ROMEO_2002, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float romeo2002(float re, float ed) {
        return callFloat(H_ROMEO_2002_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double sonnadGoudar2006(double re, double ed) {
        return callDouble(H_SONNAD_GOUDAR_2006, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float sonnadGoudar2006(float re, float ed) {
        return callFloat(H_SONNAD_GOUDAR_2006_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double raoKumar2007(double re, double ed) {
        return callDouble(H_RAO_KUMAR_2007, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float raoKumar2007(float re, float ed) {
        return callFloat(H_RAO_KUMAR_2007_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double buzzelli2008(double re, double ed) {
        return callDouble(H_BUZZELLI_2008, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float buzzelli2008(float re, float ed) {
        return callFloat(H_BUZZELLI_2008_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double avciKaragoz2009(double re, double ed) {
        return callDouble(H_AVCI_KARAGOZ_2009, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float avciKaragoz2009(float re, float ed) {
        return callFloat(H_AVCI_KARAGOZ_2009_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double papaevangelo2010(double re, double ed) {
        return callDouble(H_PAPAEVANGELO_2010, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float papaevangelo2010(float re, float ed) {
        return callFloat(H_PAPAEVANGELO_2010_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double brkic2011_1(double re, double ed) {
        return callDouble(H_BRKIC_2011_1, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float brkic2011_1(float re, float ed) {
        return callFloat(H_BRKIC_2011_1_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double brkic2011_2(double re, double ed) {
        return callDouble(H_BRKIC_2011_2, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float brkic2011_2(float re, float ed) {
        return callFloat(H_BRKIC_2011_2_F32, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double fang2011(double re, double ed) {
        return callDouble(H_FANG_2011, re, ed);
    }

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float fang2011(float re, float ed) {
        return callFloat(H_FANG_2011_F32, re, ed);
    }

    /**
     * Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double laminar(double re) {
        return callDouble(H_LAMINAR, re);
    }

    /**
     * Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float laminar(float re) {
        return callFloat(H_LAMINAR_F32, re);
    }

    /**
     * Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double blasius(double re) {
        return callDouble(H_BLASIUS, re);
    }

    /**
     * Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float blasius(float re) {
        return callFloat(H_BLASIUS_F32, re);
    }

    /**
     * Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than blasius.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double prandtlVonKarmanNikuradse(double re) {
        return callDouble(H_PRANDTL_VON_KARMAN_NIKURADSE, re);
    }

    /**
     * Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than blasius.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float prandtlVonKarmanNikuradse(float re) {
        return callFloat(H_PRANDTL_VON_KARMAN_NIKURADSE_F32, re);
    }

    /**
     * Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
     *
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double vonKarman(double ed) {
        return callDouble(H_VON_KARMAN, ed);
    }

    /**
     * Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
     *
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float vonKarman(float ed) {
        return callFloat(H_VON_KARMAN_F32, ed);
    }

    /**
     * Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double frictionFactor(double re, double ed) {
        return callDouble(H_FRICTION_FACTOR, re, ed);
    }

    /**
     * Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float frictionFactor(float re, float ed) {
        return callFloat(H_FRICTION_FACTOR_F32, re, ed);
    }

    /**
     * Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
     *
     * @param method the method to use
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double frictionFactorWith(Method method, double re, double ed) {
        return callDouble(H_FRICTION_FACTOR_WITH, method.code(), re, ed);
    }

    /**
     * Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
     *
     * @param method the method to use
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float frictionFactorWith(Method method, float re, float ed) {
        return callFloat(H_FRICTION_FACTOR_WITH_F32, method.code(), re, ed);
    }

    /**
     * Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
     *
     * @param fd the Darcy friction factor, no unit
     * @param l the pipe length in m
     * @param d the inside diameter in m
     * @param rho the fluid density in kg/m3
     * @param v the mean speed in m/s
     * @return the result (pressure drop in Pa), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double darcyWeisbach(double fd, double l, double d, double rho, double v) {
        return callDouble(H_DARCY_WEISBACH, fd, l, d, rho, v);
    }

    /**
     * Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
     *
     * @param fd the Darcy friction factor, no unit
     * @param l the pipe length in m
     * @param d the inside diameter in m
     * @param rho the fluid density in kg/m3
     * @param v the mean speed in m/s
     * @return the result (pressure drop in Pa), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float darcyWeisbach(float fd, float l, float d, float rho, float v) {
        return callFloat(H_DARCY_WEISBACH_F32, fd, l, d, rho, v);
    }

    /**
     * Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
     *
     * @param m the mass flow in kg/s
     * @param rho the fluid density in kg/m3
     * @param mu the dynamic viscosity in Pa s
     * @param d the inside diameter in m
     * @param roughness the wall roughness in m
     * @param l the pipe length in m
     * @return the result (pressure drop in Pa), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double onePhaseDp(double m, double rho, double mu, double d, double roughness, double l) {
        return callDouble(H_ONE_PHASE_DP, m, rho, mu, d, roughness, l);
    }

    /**
     * Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
     *
     * @param m the mass flow in kg/s
     * @param rho the fluid density in kg/m3
     * @param mu the dynamic viscosity in Pa s
     * @param d the inside diameter in m
     * @param roughness the wall roughness in m
     * @param l the pipe length in m
     * @return the result (pressure drop in Pa), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float onePhaseDp(float m, float rho, float mu, float d, float roughness, float l) {
        return callFloat(H_ONE_PHASE_DP_F32, m, rho, mu, d, roughness, l);
    }

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
     *
     * @param aspectRatio the smaller side divided by the larger side, from 0 to 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double rectangularLaminarProduct(double aspectRatio) {
        return callDouble(H_RECTANGULAR_LAMINAR_PRODUCT, aspectRatio);
    }

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
     *
     * @param aspectRatio the smaller side divided by the larger side, from 0 to 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float rectangularLaminarProduct(float aspectRatio) {
        return callFloat(H_RECTANGULAR_LAMINAR_PRODUCT_F32, aspectRatio);
    }

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
     *
     * @param radiusRatio the inner radius divided by the outer radius, from 0 up to but excluding 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double annularLaminarProduct(double radiusRatio) {
        return callDouble(H_ANNULAR_LAMINAR_PRODUCT, radiusRatio);
    }

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
     *
     * @param radiusRatio the inner radius divided by the outer radius, from 0 up to but excluding 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float annularLaminarProduct(float radiusRatio) {
        return callFloat(H_ANNULAR_LAMINAR_PRODUCT_F32, radiusRatio);
    }

    /**
     * Turns the width and height of a rectangular duct into its hydraulic diameter.
     *
     * @param width the width in m
     * @param height the height in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double rectangularHydraulicDiameter(double width, double height) {
        return callDouble(H_RECTANGULAR_HYDRAULIC_DIAMETER, width, height);
    }

    /**
     * Turns the width and height of a rectangular duct into its hydraulic diameter.
     *
     * @param width the width in m
     * @param height the height in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float rectangularHydraulicDiameter(float width, float height) {
        return callFloat(H_RECTANGULAR_HYDRAULIC_DIAMETER_F32, width, height);
    }

    /**
     * Gives the hydraulic diameter of the space between concentric round walls.
     *
     * @param innerRadius the inner radius in m
     * @param outerRadius the outer radius in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static double annularHydraulicDiameter(double innerRadius, double outerRadius) {
        return callDouble(H_ANNULAR_HYDRAULIC_DIAMETER, innerRadius, outerRadius);
    }

    /**
     * Gives the hydraulic diameter of the space between concentric round walls.
     *
     * @param innerRadius the inner radius in m
     * @param outerRadius the outer radius in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    public static float annularHydraulicDiameter(float innerRadius, float outerRadius) {
        return callFloat(H_ANNULAR_HYDRAULIC_DIAMETER_F32, innerRadius, outerRadius);
    }

    // GENERATED-PROPAGATE-BEGIN
    /**
     * Propagates the standard deviations of the inputs of {@code colebrook} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult colebrook(Measured re, Measured ed) {
        return colebrookPropagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code colebrook} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult colebrookPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.COLEBROOK, -1, "colebrook",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code colebrook} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult colebrookPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.COLEBROOK_F32, -1, "colebrook",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code clamond} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult clamond(Measured re, Measured ed) {
        return clamondPropagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code clamond} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult clamondPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CLAMOND, -1, "clamond",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code clamond} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult clamondPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CLAMOND_F32, -1, "clamond",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code moody} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult moody(Measured re, Measured ed) {
        return moodyPropagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code moody} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult moodyPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.MOODY, -1, "moody",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code moody} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult moodyPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.MOODY_F32, -1, "moody",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code alshul1952} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult alshul1952(Measured re, Measured ed) {
        return alshul1952Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code alshul1952} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult alshul1952Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ALSHUL_1952, -1, "alshul1952",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code alshul1952} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult alshul1952Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ALSHUL_1952_F32, -1, "alshul1952",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code wood1966} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult wood1966(Measured re, Measured ed) {
        return wood1966Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code wood1966} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult wood1966Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.WOOD_1966, -1, "wood1966",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code wood1966} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult wood1966Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.WOOD_1966_F32, -1, "wood1966",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code churchill1973} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult churchill1973(Measured re, Measured ed) {
        return churchill1973Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code churchill1973} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult churchill1973Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CHURCHILL_1973, -1, "churchill1973",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code churchill1973} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult churchill1973Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CHURCHILL_1973_F32, -1, "churchill1973",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code eck1973} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult eck1973(Measured re, Measured ed) {
        return eck1973Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code eck1973} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult eck1973Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ECK_1973, -1, "eck1973",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code eck1973} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult eck1973Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ECK_1973_F32, -1, "eck1973",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code jain1976} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult jain1976(Measured re, Measured ed) {
        return jain1976Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code jain1976} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult jain1976Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.JAIN_1976, -1, "jain1976",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code jain1976} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult jain1976Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.JAIN_1976_F32, -1, "jain1976",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code swameeJain1976} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult swameeJain1976(Measured re, Measured ed) {
        return swameeJain1976Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code swameeJain1976} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult swameeJain1976Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SWAMEE_JAIN_1976, -1, "swameeJain1976",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code swameeJain1976} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult swameeJain1976Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SWAMEE_JAIN_1976_F32, -1, "swameeJain1976",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code churchill1977} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult churchill1977(Measured re, Measured ed) {
        return churchill1977Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code churchill1977} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult churchill1977Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CHURCHILL_1977, -1, "churchill1977",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code churchill1977} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult churchill1977Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CHURCHILL_1977_F32, -1, "churchill1977",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code chen1979} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult chen1979(Measured re, Measured ed) {
        return chen1979Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code chen1979} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult chen1979Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CHEN_1979, -1, "chen1979",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code chen1979} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult chen1979Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.CHEN_1979_F32, -1, "chen1979",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code round1980} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult round1980(Measured re, Measured ed) {
        return round1980Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code round1980} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult round1980Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ROUND_1980, -1, "round1980",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code round1980} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult round1980Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ROUND_1980_F32, -1, "round1980",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code shacham1980} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult shacham1980(Measured re, Measured ed) {
        return shacham1980Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code shacham1980} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult shacham1980Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SHACHAM_1980, -1, "shacham1980",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code shacham1980} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult shacham1980Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SHACHAM_1980_F32, -1, "shacham1980",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code barr1981} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult barr1981(Measured re, Measured ed) {
        return barr1981Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code barr1981} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult barr1981Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BARR_1981, -1, "barr1981",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code barr1981} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult barr1981Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BARR_1981_F32, -1, "barr1981",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code zigrangSylvester1} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult zigrangSylvester1(Measured re, Measured ed) {
        return zigrangSylvester1Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code zigrangSylvester1} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult zigrangSylvester1Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ZIGRANG_SYLVESTER_1, -1, "zigrangSylvester1",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code zigrangSylvester1} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult zigrangSylvester1Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ZIGRANG_SYLVESTER_1_F32, -1, "zigrangSylvester1",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code zigrangSylvester2} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult zigrangSylvester2(Measured re, Measured ed) {
        return zigrangSylvester2Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code zigrangSylvester2} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult zigrangSylvester2Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ZIGRANG_SYLVESTER_2, -1, "zigrangSylvester2",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code zigrangSylvester2} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult zigrangSylvester2Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ZIGRANG_SYLVESTER_2_F32, -1, "zigrangSylvester2",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code haaland} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult haaland(Measured re, Measured ed) {
        return haalandPropagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code haaland} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult haalandPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.HAALAND, -1, "haaland",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code haaland} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult haalandPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.HAALAND_F32, -1, "haaland",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code serghides1} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult serghides1(Measured re, Measured ed) {
        return serghides1Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code serghides1} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult serghides1Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SERGHIDES_1, -1, "serghides1",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code serghides1} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult serghides1Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SERGHIDES_1_F32, -1, "serghides1",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code serghides2} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult serghides2(Measured re, Measured ed) {
        return serghides2Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code serghides2} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult serghides2Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SERGHIDES_2, -1, "serghides2",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code serghides2} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult serghides2Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SERGHIDES_2_F32, -1, "serghides2",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code tsal1989} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult tsal1989(Measured re, Measured ed) {
        return tsal1989Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code tsal1989} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult tsal1989Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.TSAL_1989, -1, "tsal1989",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code tsal1989} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult tsal1989Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.TSAL_1989_F32, -1, "tsal1989",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code manadilli1997} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult manadilli1997(Measured re, Measured ed) {
        return manadilli1997Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code manadilli1997} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult manadilli1997Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.MANADILLI_1997, -1, "manadilli1997",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code manadilli1997} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult manadilli1997Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.MANADILLI_1997_F32, -1, "manadilli1997",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code romeo2002} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult romeo2002(Measured re, Measured ed) {
        return romeo2002Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code romeo2002} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult romeo2002Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ROMEO_2002, -1, "romeo2002",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code romeo2002} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult romeo2002Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ROMEO_2002_F32, -1, "romeo2002",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code sonnadGoudar2006} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult sonnadGoudar2006(Measured re, Measured ed) {
        return sonnadGoudar2006Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code sonnadGoudar2006} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult sonnadGoudar2006Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SONNAD_GOUDAR_2006, -1, "sonnadGoudar2006",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code sonnadGoudar2006} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult sonnadGoudar2006Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.SONNAD_GOUDAR_2006_F32, -1, "sonnadGoudar2006",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code raoKumar2007} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult raoKumar2007(Measured re, Measured ed) {
        return raoKumar2007Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code raoKumar2007} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult raoKumar2007Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.RAO_KUMAR_2007, -1, "raoKumar2007",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code raoKumar2007} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult raoKumar2007Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.RAO_KUMAR_2007_F32, -1, "raoKumar2007",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code buzzelli2008} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult buzzelli2008(Measured re, Measured ed) {
        return buzzelli2008Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code buzzelli2008} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult buzzelli2008Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BUZZELLI_2008, -1, "buzzelli2008",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code buzzelli2008} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult buzzelli2008Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BUZZELLI_2008_F32, -1, "buzzelli2008",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code avciKaragoz2009} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult avciKaragoz2009(Measured re, Measured ed) {
        return avciKaragoz2009Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code avciKaragoz2009} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult avciKaragoz2009Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.AVCI_KARAGOZ_2009, -1, "avciKaragoz2009",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code avciKaragoz2009} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult avciKaragoz2009Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.AVCI_KARAGOZ_2009_F32, -1, "avciKaragoz2009",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code papaevangelo2010} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult papaevangelo2010(Measured re, Measured ed) {
        return papaevangelo2010Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code papaevangelo2010} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult papaevangelo2010Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.PAPAEVANGELO_2010, -1, "papaevangelo2010",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code papaevangelo2010} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult papaevangelo2010Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.PAPAEVANGELO_2010_F32, -1, "papaevangelo2010",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code brkic2011_1} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult brkic2011_1(Measured re, Measured ed) {
        return brkic2011_1Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code brkic2011_1} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult brkic2011_1Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BRKIC_2011_1, -1, "brkic2011_1",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code brkic2011_1} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult brkic2011_1Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BRKIC_2011_1_F32, -1, "brkic2011_1",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code brkic2011_2} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult brkic2011_2(Measured re, Measured ed) {
        return brkic2011_2Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code brkic2011_2} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult brkic2011_2Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BRKIC_2011_2, -1, "brkic2011_2",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code brkic2011_2} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult brkic2011_2Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BRKIC_2011_2_F32, -1, "brkic2011_2",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code fang2011} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult fang2011(Measured re, Measured ed) {
        return fang2011Propagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code fang2011} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult fang2011Propagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.FANG_2011, -1, "fang2011",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code fang2011} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult fang2011Propagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.FANG_2011_F32, -1, "fang2011",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code frictionFactor} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionFactor(Measured re, Measured ed) {
        return frictionFactorPropagate(new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code frictionFactor} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionFactorPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.FRICTION_FACTOR, -1, "frictionFactor",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code frictionFactor} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionFactorPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.FRICTION_FACTOR_F32, -1, "frictionFactor",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code laminar} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult laminar(Measured re) {
        return laminarPropagate(new double[] {re.value()},
            new double[] {re.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code laminar} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult laminarPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.LAMINAR, -1, "laminar",
            new String[] {"re"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code laminar} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult laminarPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.LAMINAR_F32, -1, "laminar",
            new String[] {"re"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code blasius} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult blasius(Measured re) {
        return blasiusPropagate(new double[] {re.value()},
            new double[] {re.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code blasius} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult blasiusPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BLASIUS, -1, "blasius",
            new String[] {"re"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code blasius} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult blasiusPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.BLASIUS_F32, -1, "blasius",
            new String[] {"re"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code prandtlVonKarmanNikuradse} through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult prandtlVonKarmanNikuradse(Measured re) {
        return prandtlVonKarmanNikuradsePropagate(new double[] {re.value()},
            new double[] {re.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code prandtlVonKarmanNikuradse} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult prandtlVonKarmanNikuradsePropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.PRANDTL_VON_KARMAN_NIKURADSE, -1, "prandtlVonKarmanNikuradse",
            new String[] {"re"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code prandtlVonKarmanNikuradse} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult prandtlVonKarmanNikuradsePropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.PRANDTL_VON_KARMAN_NIKURADSE_F32, -1, "prandtlVonKarmanNikuradse",
            new String[] {"re"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code vonKarman} through the C function.
     *
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult vonKarman(Measured ed) {
        return vonKarmanPropagate(new double[] {ed.value()},
            new double[] {ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code vonKarman} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult vonKarmanPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.VON_KARMAN, -1, "vonKarman",
            new String[] {"ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code vonKarman} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult vonKarmanPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.VON_KARMAN_F32, -1, "vonKarman",
            new String[] {"ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code darcyWeisbach} through the C function.
     *
     * @param fd the input with its standard deviation, in the unit of the plain call
     * @param l the input with its standard deviation, in the unit of the plain call
     * @param d the input with its standard deviation, in the unit of the plain call
     * @param rho the input with its standard deviation, in the unit of the plain call
     * @param v the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult darcyWeisbach(Measured fd, Measured l, Measured d, Measured rho, Measured v) {
        return darcyWeisbachPropagate(new double[] {fd.value(), l.value(), d.value(), rho.value(), v.value()},
            new double[] {fd.stdDev(), l.stdDev(), d.stdDev(), rho.stdDev(), v.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code darcyWeisbach} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult darcyWeisbachPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.DARCY_WEISBACH, -1, "darcyWeisbach",
            new String[] {"fd", "l", "d", "rho", "v"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code darcyWeisbach} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult darcyWeisbachPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.DARCY_WEISBACH_F32, -1, "darcyWeisbach",
            new String[] {"fd", "l", "d", "rho", "v"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code onePhaseDp} through the C function.
     *
     * @param m the input with its standard deviation, in the unit of the plain call
     * @param rho the input with its standard deviation, in the unit of the plain call
     * @param mu the input with its standard deviation, in the unit of the plain call
     * @param d the input with its standard deviation, in the unit of the plain call
     * @param roughness the input with its standard deviation, in the unit of the plain call
     * @param l the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult onePhaseDp(Measured m, Measured rho, Measured mu, Measured d, Measured roughness, Measured l) {
        return onePhaseDpPropagate(new double[] {m.value(), rho.value(), mu.value(), d.value(), roughness.value(), l.value()},
            new double[] {m.stdDev(), rho.stdDev(), mu.stdDev(), d.stdDev(), roughness.stdDev(), l.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code onePhaseDp} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult onePhaseDpPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ONE_PHASE_DP, -1, "onePhaseDp",
            new String[] {"m", "rho", "mu", "d", "roughness", "l"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code onePhaseDp} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult onePhaseDpPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ONE_PHASE_DP_F32, -1, "onePhaseDp",
            new String[] {"m", "rho", "mu", "d", "roughness", "l"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code rectangularLaminarProduct} through the C function.
     *
     * @param aspectRatio the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularLaminarProduct(Measured aspectRatio) {
        return rectangularLaminarProductPropagate(new double[] {aspectRatio.value()},
            new double[] {aspectRatio.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code rectangularLaminarProduct} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularLaminarProductPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.RECTANGULAR_LAMINAR_PRODUCT, -1, "rectangularLaminarProduct",
            new String[] {"aspectRatio"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code rectangularLaminarProduct} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularLaminarProductPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.RECTANGULAR_LAMINAR_PRODUCT_F32, -1, "rectangularLaminarProduct",
            new String[] {"aspectRatio"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code annularLaminarProduct} through the C function.
     *
     * @param radiusRatio the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult annularLaminarProduct(Measured radiusRatio) {
        return annularLaminarProductPropagate(new double[] {radiusRatio.value()},
            new double[] {radiusRatio.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code annularLaminarProduct} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult annularLaminarProductPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ANNULAR_LAMINAR_PRODUCT, -1, "annularLaminarProduct",
            new String[] {"radiusRatio"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code annularLaminarProduct} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult annularLaminarProductPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ANNULAR_LAMINAR_PRODUCT_F32, -1, "annularLaminarProduct",
            new String[] {"radiusRatio"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code rectangularHydraulicDiameter} through the C function.
     *
     * @param width the input with its standard deviation, in the unit of the plain call
     * @param height the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularHydraulicDiameter(Measured width, Measured height) {
        return rectangularHydraulicDiameterPropagate(new double[] {width.value(), height.value()},
            new double[] {width.stdDev(), height.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code rectangularHydraulicDiameter} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularHydraulicDiameterPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.RECTANGULAR_HYDRAULIC_DIAMETER, -1, "rectangularHydraulicDiameter",
            new String[] {"width", "height"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code rectangularHydraulicDiameter} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularHydraulicDiameterPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.RECTANGULAR_HYDRAULIC_DIAMETER_F32, -1, "rectangularHydraulicDiameter",
            new String[] {"width", "height"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code annularHydraulicDiameter} through the C function.
     *
     * @param innerRadius the input with its standard deviation, in the unit of the plain call
     * @param outerRadius the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult annularHydraulicDiameter(Measured innerRadius, Measured outerRadius) {
        return annularHydraulicDiameterPropagate(new double[] {innerRadius.value(), outerRadius.value()},
            new double[] {innerRadius.stdDev(), outerRadius.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code annularHydraulicDiameter} with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult annularHydraulicDiameterPropagate(double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ANNULAR_HYDRAULIC_DIAMETER, -1, "annularHydraulicDiameter",
            new String[] {"innerRadius", "outerRadius"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code annularHydraulicDiameter} with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult annularHydraulicDiameterPropagate(float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.ANNULAR_HYDRAULIC_DIAMETER_F32, -1, "annularHydraulicDiameter",
            new String[] {"innerRadius", "outerRadius"}, x, stdDev, correlation);
    }

    /**
     * Propagates the standard deviations of the inputs of {@code frictionFactorWith} through the C function.
     *
     * @param method the method to use
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionFactorWith(Method method, Measured re, Measured ed) {
        return frictionFactorWithPropagate(method, new double[] {re.value(), ed.value()},
            new double[] {re.stdDev(), ed.stdDev()}, null);
    }

    /**
     * Propagates standard deviations through {@code frictionFactorWith} with arrays (double precision).
     *
     * @param method the method to use
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionFactorWithPropagate(Method method, double[] x, double[] stdDev, double[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.FRICTION_FACTOR_WITH, method.code(), "frictionFactorWith",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    /**
     * Propagates standard deviations through {@code frictionFactorWith} with arrays (float precision).
     *
     * @param method the method to use
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionFactorWithPropagate(Method method, float[] x, float[] stdDev, float[][] correlation) {
        return Uncertainty.propagate(PropagateHandles.FRICTION_FACTOR_WITH_F32, method.code(), "frictionFactorWith",
            new String[] {"re", "ed"}, x, stdDev, correlation);
    }

    // GENERATED-PROPAGATE-END

    private static double callDouble(MethodHandle h, int method, double a, double b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            int status = (int) h.invokeExact(method, a, b, out);
            return checkDouble(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static double callDouble(MethodHandle h, double p0) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            int status = (int) h.invokeExact(p0, out);
            return checkDouble(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static double callDouble(MethodHandle h, double p0, double p1) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            int status = (int) h.invokeExact(p0, p1, out);
            return checkDouble(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static double callDouble(MethodHandle h, double p0, double p1, double p2, double p3, double p4) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            int status = (int) h.invokeExact(p0, p1, p2, p3, p4, out);
            return checkDouble(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static double callDouble(MethodHandle h, double p0, double p1, double p2, double p3, double p4, double p5) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            int status = (int) h.invokeExact(p0, p1, p2, p3, p4, p5, out);
            return checkDouble(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static double checkDouble(int status, MemorySegment out) {
        if (status != 0) {
            throw NativeLib.error(status);
        }
        return out.get(ValueLayout.JAVA_DOUBLE, 0);
    }

    private static float callFloat(MethodHandle h, int method, float a, float b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            int status = (int) h.invokeExact(method, a, b, out);
            return checkFloat(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static float callFloat(MethodHandle h, float p0) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            int status = (int) h.invokeExact(p0, out);
            return checkFloat(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static float callFloat(MethodHandle h, float p0, float p1) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            int status = (int) h.invokeExact(p0, p1, out);
            return checkFloat(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static float callFloat(MethodHandle h, float p0, float p1, float p2, float p3, float p4) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            int status = (int) h.invokeExact(p0, p1, p2, p3, p4, out);
            return checkFloat(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static float callFloat(MethodHandle h, float p0, float p1, float p2, float p3, float p4, float p5) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            int status = (int) h.invokeExact(p0, p1, p2, p3, p4, p5, out);
            return checkFloat(status, out);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static float checkFloat(int status, MemorySegment out) {
        if (status != 0) {
            throw NativeLib.error(status);
        }
        return out.get(ValueLayout.JAVA_FLOAT, 0);
    }
}
