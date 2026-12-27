// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.fluidfriction.kotlin

import com.ricemath.fluidfriction.FluidFriction as JavaFluidFriction

/**
 * The functions of the library. Each function calls the Java class of the same name
 * and does no calculation. The `Double`, `Float`, `Measured` and array forms of a
 * function have the same name.
 */
object FluidFriction {
    /**
     * Darcy friction factors and single phase pipe pressure drop. Every method calls the C library
     * `ricemath_fluid_friction_capi`. Each call uses its own confined arena and keeps no memory.
     * The methods are safe to call from more than one thread. Lengths are in m, mass flow in kg/s,
     * density in kg/m3, viscosity in Pa s, speed in m/s and pressure drop in Pa. Friction factors have no unit.
     * /
     * public final class FluidFriction {
     *     private static final MethodHandle H_COLEBROOK = NativeLib.handle("rm_friction_colebrook", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_COLEBROOK_F32 = NativeLib.handle("rm_friction_colebrook_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CLAMOND = NativeLib.handle("rm_friction_clamond", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CLAMOND_F32 = NativeLib.handle("rm_friction_clamond_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_MOODY = NativeLib.handle("rm_friction_moody", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_MOODY_F32 = NativeLib.handle("rm_friction_moody_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ALSHUL_1952 = NativeLib.handle("rm_friction_alshul_1952", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ALSHUL_1952_F32 = NativeLib.handle("rm_friction_alshul_1952_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_WOOD_1966 = NativeLib.handle("rm_friction_wood_1966", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_WOOD_1966_F32 = NativeLib.handle("rm_friction_wood_1966_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CHURCHILL_1973 = NativeLib.handle("rm_friction_churchill_1973", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CHURCHILL_1973_F32 = NativeLib.handle("rm_friction_churchill_1973_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ECK_1973 = NativeLib.handle("rm_friction_eck_1973", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ECK_1973_F32 = NativeLib.handle("rm_friction_eck_1973_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_JAIN_1976 = NativeLib.handle("rm_friction_jain_1976", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_JAIN_1976_F32 = NativeLib.handle("rm_friction_jain_1976_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SWAMEE_JAIN_1976 = NativeLib.handle("rm_friction_swamee_jain_1976", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SWAMEE_JAIN_1976_F32 = NativeLib.handle("rm_friction_swamee_jain_1976_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CHURCHILL_1977 = NativeLib.handle("rm_friction_churchill_1977", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CHURCHILL_1977_F32 = NativeLib.handle("rm_friction_churchill_1977_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CHEN_1979 = NativeLib.handle("rm_friction_chen_1979", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_CHEN_1979_F32 = NativeLib.handle("rm_friction_chen_1979_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ROUND_1980 = NativeLib.handle("rm_friction_round_1980", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ROUND_1980_F32 = NativeLib.handle("rm_friction_round_1980_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SHACHAM_1980 = NativeLib.handle("rm_friction_shacham_1980", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SHACHAM_1980_F32 = NativeLib.handle("rm_friction_shacham_1980_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BARR_1981 = NativeLib.handle("rm_friction_barr_1981", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BARR_1981_F32 = NativeLib.handle("rm_friction_barr_1981_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ZIGRANG_SYLVESTER_1 = NativeLib.handle("rm_friction_zigrang_sylvester_1", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ZIGRANG_SYLVESTER_1_F32 = NativeLib.handle("rm_friction_zigrang_sylvester_1_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ZIGRANG_SYLVESTER_2 = NativeLib.handle("rm_friction_zigrang_sylvester_2", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ZIGRANG_SYLVESTER_2_F32 = NativeLib.handle("rm_friction_zigrang_sylvester_2_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_HAALAND = NativeLib.handle("rm_friction_haaland", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_HAALAND_F32 = NativeLib.handle("rm_friction_haaland_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SERGHIDES_1 = NativeLib.handle("rm_friction_serghides_1", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SERGHIDES_1_F32 = NativeLib.handle("rm_friction_serghides_1_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SERGHIDES_2 = NativeLib.handle("rm_friction_serghides_2", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SERGHIDES_2_F32 = NativeLib.handle("rm_friction_serghides_2_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_TSAL_1989 = NativeLib.handle("rm_friction_tsal_1989", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_TSAL_1989_F32 = NativeLib.handle("rm_friction_tsal_1989_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_MANADILLI_1997 = NativeLib.handle("rm_friction_manadilli_1997", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_MANADILLI_1997_F32 = NativeLib.handle("rm_friction_manadilli_1997_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ROMEO_2002 = NativeLib.handle("rm_friction_romeo_2002", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ROMEO_2002_F32 = NativeLib.handle("rm_friction_romeo_2002_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SONNAD_GOUDAR_2006 = NativeLib.handle("rm_friction_sonnad_goudar_2006", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_SONNAD_GOUDAR_2006_F32 = NativeLib.handle("rm_friction_sonnad_goudar_2006_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_RAO_KUMAR_2007 = NativeLib.handle("rm_friction_rao_kumar_2007", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_RAO_KUMAR_2007_F32 = NativeLib.handle("rm_friction_rao_kumar_2007_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BUZZELLI_2008 = NativeLib.handle("rm_friction_buzzelli_2008", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BUZZELLI_2008_F32 = NativeLib.handle("rm_friction_buzzelli_2008_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_AVCI_KARAGOZ_2009 = NativeLib.handle("rm_friction_avci_karagoz_2009", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_AVCI_KARAGOZ_2009_F32 = NativeLib.handle("rm_friction_avci_karagoz_2009_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_PAPAEVANGELO_2010 = NativeLib.handle("rm_friction_papaevangelo_2010", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_PAPAEVANGELO_2010_F32 = NativeLib.handle("rm_friction_papaevangelo_2010_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BRKIC_2011_1 = NativeLib.handle("rm_friction_brkic_2011_1", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BRKIC_2011_1_F32 = NativeLib.handle("rm_friction_brkic_2011_1_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BRKIC_2011_2 = NativeLib.handle("rm_friction_brkic_2011_2", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BRKIC_2011_2_F32 = NativeLib.handle("rm_friction_brkic_2011_2_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_FANG_2011 = NativeLib.handle("rm_friction_fang_2011", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_FANG_2011_F32 = NativeLib.handle("rm_friction_fang_2011_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_LAMINAR = NativeLib.handle("rm_friction_laminar", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_LAMINAR_F32 = NativeLib.handle("rm_friction_laminar_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BLASIUS = NativeLib.handle("rm_friction_blasius", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_BLASIUS_F32 = NativeLib.handle("rm_friction_blasius_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_PRANDTL_VON_KARMAN_NIKURADSE = NativeLib.handle("rm_friction_prandtl_von_karman_nikuradse", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_PRANDTL_VON_KARMAN_NIKURADSE_F32 = NativeLib.handle("rm_friction_prandtl_von_karman_nikuradse_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_VON_KARMAN = NativeLib.handle("rm_friction_von_karman", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_VON_KARMAN_F32 = NativeLib.handle("rm_friction_von_karman_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_FRICTION_FACTOR = NativeLib.handle("rm_friction_friction_factor", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_FRICTION_FACTOR_F32 = NativeLib.handle("rm_friction_friction_factor_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_FRICTION_FACTOR_WITH = NativeLib.handle("rm_friction_friction_factor_with", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_FRICTION_FACTOR_WITH_F32 = NativeLib.handle("rm_friction_friction_factor_with_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_DARCY_WEISBACH = NativeLib.handle("rm_friction_darcy_weisbach", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_DARCY_WEISBACH_F32 = NativeLib.handle("rm_friction_darcy_weisbach_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ONE_PHASE_DP = NativeLib.handle("rm_friction_one_phase_dp", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ONE_PHASE_DP_F32 = NativeLib.handle("rm_friction_one_phase_dp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_RECTANGULAR_LAMINAR_PRODUCT = NativeLib.handle("rm_friction_rectangular_laminar_product", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_RECTANGULAR_LAMINAR_PRODUCT_F32 = NativeLib.handle("rm_friction_rectangular_laminar_product_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ANNULAR_LAMINAR_PRODUCT = NativeLib.handle("rm_friction_annular_laminar_product", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ANNULAR_LAMINAR_PRODUCT_F32 = NativeLib.handle("rm_friction_annular_laminar_product_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_RECTANGULAR_HYDRAULIC_DIAMETER = NativeLib.handle("rm_friction_rectangular_hydraulic_diameter", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_RECTANGULAR_HYDRAULIC_DIAMETER_F32 = NativeLib.handle("rm_friction_rectangular_hydraulic_diameter_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ANNULAR_HYDRAULIC_DIAMETER = NativeLib.handle("rm_friction_annular_hydraulic_diameter", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS));
     *     private static final MethodHandle H_ANNULAR_HYDRAULIC_DIAMETER_F32 = NativeLib.handle("rm_friction_annular_hydraulic_diameter_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS));
     *
     *     private FluidFriction() {
     *     }
     *
     *     /**
     * Returns the version text of the C library.
     *
     * @return the version
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_version")
    @JvmStatic
    fun version(): String = JavaFluidFriction.version()

    /**
     * Returns the number of methods that the C library has.
     *
     * @return the number of methods
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_method_count")
    @JvmStatic
    fun methodCount(): Int = JavaFluidFriction.methodCount()

    /**
     * Returns the short text name of a method.
     *
     * @param method the method
     * @return the name, for example `moody`
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_method_name")
    @JvmStatic
    fun methodName(method: Method): String = JavaFluidFriction.methodName(method)

    /**
     * Returns the Reynolds number below which the flow in a round pipe counts as laminar.
     *
     * @return 2040
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_laminar_transition_pipe")
    @JvmStatic
    fun laminarTransitionPipe(): Double = JavaFluidFriction.laminarTransitionPipe()

    /**
     * Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_colebrook")
    @JvmStatic
    fun colebrook(re: Double, ed: Double): Double = JavaFluidFriction.colebrook(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_colebrook_f32")
    @JvmStatic
    fun colebrook(re: Float, ed: Float): Float = JavaFluidFriction.colebrook(re, ed)

    /**
     * Tells you the friction factor for swirling flow. It is almost as exact as colebrook and it is faster. It is the best choice for most work.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_clamond")
    @JvmStatic
    fun clamond(re: Double, ed: Double): Double = JavaFluidFriction.clamond(re, ed)

    /**
     * Tells you the friction factor for swirling flow. It is almost as exact as colebrook and it is faster. It is the best choice for most work.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_clamond_f32")
    @JvmStatic
    fun clamond(re: Float, ed: Float): Float = JavaFluidFriction.clamond(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_moody")
    @JvmStatic
    fun moody(re: Double, ed: Double): Double = JavaFluidFriction.moody(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_moody_f32")
    @JvmStatic
    fun moody(re: Float, ed: Float): Float = JavaFluidFriction.moody(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_alshul_1952")
    @JvmStatic
    fun alshul1952(re: Double, ed: Double): Double = JavaFluidFriction.alshul1952(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_alshul_1952_f32")
    @JvmStatic
    fun alshul1952(re: Float, ed: Float): Float = JavaFluidFriction.alshul1952(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_wood_1966")
    @JvmStatic
    fun wood1966(re: Double, ed: Double): Double = JavaFluidFriction.wood1966(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_wood_1966_f32")
    @JvmStatic
    fun wood1966(re: Float, ed: Float): Float = JavaFluidFriction.wood1966(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1973")
    @JvmStatic
    fun churchill1973(re: Double, ed: Double): Double = JavaFluidFriction.churchill1973(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1973_f32")
    @JvmStatic
    fun churchill1973(re: Float, ed: Float): Float = JavaFluidFriction.churchill1973(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_eck_1973")
    @JvmStatic
    fun eck1973(re: Double, ed: Double): Double = JavaFluidFriction.eck1973(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_eck_1973_f32")
    @JvmStatic
    fun eck1973(re: Float, ed: Float): Float = JavaFluidFriction.eck1973(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_jain_1976")
    @JvmStatic
    fun jain1976(re: Double, ed: Double): Double = JavaFluidFriction.jain1976(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_jain_1976_f32")
    @JvmStatic
    fun jain1976(re: Float, ed: Float): Float = JavaFluidFriction.jain1976(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_swamee_jain_1976")
    @JvmStatic
    fun swameeJain1976(re: Double, ed: Double): Double = JavaFluidFriction.swameeJain1976(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_swamee_jain_1976_f32")
    @JvmStatic
    fun swameeJain1976(re: Float, ed: Float): Float = JavaFluidFriction.swameeJain1976(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1977")
    @JvmStatic
    fun churchill1977(re: Double, ed: Double): Double = JavaFluidFriction.churchill1977(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1977_f32")
    @JvmStatic
    fun churchill1977(re: Float, ed: Float): Float = JavaFluidFriction.churchill1977(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_chen_1979")
    @JvmStatic
    fun chen1979(re: Double, ed: Double): Double = JavaFluidFriction.chen1979(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_chen_1979_f32")
    @JvmStatic
    fun chen1979(re: Float, ed: Float): Float = JavaFluidFriction.chen1979(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_round_1980")
    @JvmStatic
    fun round1980(re: Double, ed: Double): Double = JavaFluidFriction.round1980(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_round_1980_f32")
    @JvmStatic
    fun round1980(re: Float, ed: Float): Float = JavaFluidFriction.round1980(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_shacham_1980")
    @JvmStatic
    fun shacham1980(re: Double, ed: Double): Double = JavaFluidFriction.shacham1980(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_shacham_1980_f32")
    @JvmStatic
    fun shacham1980(re: Float, ed: Float): Float = JavaFluidFriction.shacham1980(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_barr_1981")
    @JvmStatic
    fun barr1981(re: Double, ed: Double): Double = JavaFluidFriction.barr1981(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_barr_1981_f32")
    @JvmStatic
    fun barr1981(re: Float, ed: Float): Float = JavaFluidFriction.barr1981(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_1")
    @JvmStatic
    fun zigrangSylvester1(re: Double, ed: Double): Double = JavaFluidFriction.zigrangSylvester1(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_1_f32")
    @JvmStatic
    fun zigrangSylvester1(re: Float, ed: Float): Float = JavaFluidFriction.zigrangSylvester1(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_2")
    @JvmStatic
    fun zigrangSylvester2(re: Double, ed: Double): Double = JavaFluidFriction.zigrangSylvester2(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_2_f32")
    @JvmStatic
    fun zigrangSylvester2(re: Float, ed: Float): Float = JavaFluidFriction.zigrangSylvester2(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_haaland")
    @JvmStatic
    fun haaland(re: Double, ed: Double): Double = JavaFluidFriction.haaland(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_haaland_f32")
    @JvmStatic
    fun haaland(re: Float, ed: Float): Float = JavaFluidFriction.haaland(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_1")
    @JvmStatic
    fun serghides1(re: Double, ed: Double): Double = JavaFluidFriction.serghides1(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_1_f32")
    @JvmStatic
    fun serghides1(re: Float, ed: Float): Float = JavaFluidFriction.serghides1(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_2")
    @JvmStatic
    fun serghides2(re: Double, ed: Double): Double = JavaFluidFriction.serghides2(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_2_f32")
    @JvmStatic
    fun serghides2(re: Float, ed: Float): Float = JavaFluidFriction.serghides2(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_tsal_1989")
    @JvmStatic
    fun tsal1989(re: Double, ed: Double): Double = JavaFluidFriction.tsal1989(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_tsal_1989_f32")
    @JvmStatic
    fun tsal1989(re: Float, ed: Float): Float = JavaFluidFriction.tsal1989(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_manadilli_1997")
    @JvmStatic
    fun manadilli1997(re: Double, ed: Double): Double = JavaFluidFriction.manadilli1997(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_manadilli_1997_f32")
    @JvmStatic
    fun manadilli1997(re: Float, ed: Float): Float = JavaFluidFriction.manadilli1997(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_romeo_2002")
    @JvmStatic
    fun romeo2002(re: Double, ed: Double): Double = JavaFluidFriction.romeo2002(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_romeo_2002_f32")
    @JvmStatic
    fun romeo2002(re: Float, ed: Float): Float = JavaFluidFriction.romeo2002(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_sonnad_goudar_2006")
    @JvmStatic
    fun sonnadGoudar2006(re: Double, ed: Double): Double = JavaFluidFriction.sonnadGoudar2006(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_sonnad_goudar_2006_f32")
    @JvmStatic
    fun sonnadGoudar2006(re: Float, ed: Float): Float = JavaFluidFriction.sonnadGoudar2006(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rao_kumar_2007")
    @JvmStatic
    fun raoKumar2007(re: Double, ed: Double): Double = JavaFluidFriction.raoKumar2007(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rao_kumar_2007_f32")
    @JvmStatic
    fun raoKumar2007(re: Float, ed: Float): Float = JavaFluidFriction.raoKumar2007(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_buzzelli_2008")
    @JvmStatic
    fun buzzelli2008(re: Double, ed: Double): Double = JavaFluidFriction.buzzelli2008(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_buzzelli_2008_f32")
    @JvmStatic
    fun buzzelli2008(re: Float, ed: Float): Float = JavaFluidFriction.buzzelli2008(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_avci_karagoz_2009")
    @JvmStatic
    fun avciKaragoz2009(re: Double, ed: Double): Double = JavaFluidFriction.avciKaragoz2009(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_avci_karagoz_2009_f32")
    @JvmStatic
    fun avciKaragoz2009(re: Float, ed: Float): Float = JavaFluidFriction.avciKaragoz2009(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_papaevangelo_2010")
    @JvmStatic
    fun papaevangelo2010(re: Double, ed: Double): Double = JavaFluidFriction.papaevangelo2010(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_papaevangelo_2010_f32")
    @JvmStatic
    fun papaevangelo2010(re: Float, ed: Float): Float = JavaFluidFriction.papaevangelo2010(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_1")
    @JvmStatic
    fun brkic2011_1(re: Double, ed: Double): Double = JavaFluidFriction.brkic2011_1(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_1_f32")
    @JvmStatic
    fun brkic2011_1(re: Float, ed: Float): Float = JavaFluidFriction.brkic2011_1(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_2")
    @JvmStatic
    fun brkic2011_2(re: Double, ed: Double): Double = JavaFluidFriction.brkic2011_2(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_2_f32")
    @JvmStatic
    fun brkic2011_2(re: Float, ed: Float): Float = JavaFluidFriction.brkic2011_2(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_fang_2011")
    @JvmStatic
    fun fang2011(re: Double, ed: Double): Double = JavaFluidFriction.fang2011(re, ed)

    /**
     * Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_fang_2011_f32")
    @JvmStatic
    fun fang2011(re: Float, ed: Float): Float = JavaFluidFriction.fang2011(re, ed)

    /**
     * Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_laminar")
    @JvmStatic
    fun laminar(re: Double): Double = JavaFluidFriction.laminar(re)

    /**
     * Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_laminar_f32")
    @JvmStatic
    fun laminar(re: Float): Float = JavaFluidFriction.laminar(re)

    /**
     * Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_blasius")
    @JvmStatic
    fun blasius(re: Double): Double = JavaFluidFriction.blasius(re)

    /**
     * Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_blasius_f32")
    @JvmStatic
    fun blasius(re: Float): Float = JavaFluidFriction.blasius(re)

    /**
     * Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than blasius.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_prandtl_von_karman_nikuradse")
    @JvmStatic
    fun prandtlVonKarmanNikuradse(re: Double): Double = JavaFluidFriction.prandtlVonKarmanNikuradse(re)

    /**
     * Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than blasius.
     *
     * @param re the Reynolds number, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_prandtl_von_karman_nikuradse_f32")
    @JvmStatic
    fun prandtlVonKarmanNikuradse(re: Float): Float = JavaFluidFriction.prandtlVonKarmanNikuradse(re)

    /**
     * Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
     *
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_von_karman")
    @JvmStatic
    fun vonKarman(ed: Double): Double = JavaFluidFriction.vonKarman(ed)

    /**
     * Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
     *
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_von_karman_f32")
    @JvmStatic
    fun vonKarman(ed: Float): Float = JavaFluidFriction.vonKarman(ed)

    /**
     * Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor")
    @JvmStatic
    fun frictionFactor(re: Double, ed: Double): Double = JavaFluidFriction.frictionFactor(re, ed)

    /**
     * Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
     *
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_f32")
    @JvmStatic
    fun frictionFactor(re: Float, ed: Float): Float = JavaFluidFriction.frictionFactor(re, ed)

    /**
     * Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
     *
     * @param method the method to use
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_with")
    @JvmStatic
    fun frictionFactorWith(method: Method, re: Double, ed: Double): Double = JavaFluidFriction.frictionFactorWith(method, re, ed)

    /**
     * Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
     *
     * @param method the method to use
     * @param re the Reynolds number, no unit
     * @param ed the relative roughness, no unit
     * @return the result (Darcy friction factor, no unit), greater than 0
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_with_f32")
    @JvmStatic
    fun frictionFactorWith(method: Method, re: Float, ed: Float): Float = JavaFluidFriction.frictionFactorWith(method, re, ed)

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
    @Wraps("rm_friction_darcy_weisbach")
    @JvmStatic
    fun darcyWeisbach(fd: Double, l: Double, d: Double, rho: Double, v: Double): Double = JavaFluidFriction.darcyWeisbach(fd, l, d, rho, v)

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
    @Wraps("rm_friction_darcy_weisbach_f32")
    @JvmStatic
    fun darcyWeisbach(fd: Float, l: Float, d: Float, rho: Float, v: Float): Float = JavaFluidFriction.darcyWeisbach(fd, l, d, rho, v)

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
    @Wraps("rm_friction_one_phase_dp")
    @JvmStatic
    fun onePhaseDp(m: Double, rho: Double, mu: Double, d: Double, roughness: Double = 0.0, l: Double): Double = JavaFluidFriction.onePhaseDp(m, rho, mu, d, roughness, l)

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
    @Wraps("rm_friction_one_phase_dp_f32")
    @JvmStatic
    fun onePhaseDp(m: Float, rho: Float, mu: Float, d: Float, roughness: Float = 0.0f, l: Float): Float = JavaFluidFriction.onePhaseDp(m, rho, mu, d, roughness, l)

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
     *
     * @param aspectRatio the smaller side divided by the larger side, from 0 to 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_laminar_product")
    @JvmStatic
    fun rectangularLaminarProduct(aspectRatio: Double): Double = JavaFluidFriction.rectangularLaminarProduct(aspectRatio)

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
     *
     * @param aspectRatio the smaller side divided by the larger side, from 0 to 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_laminar_product_f32")
    @JvmStatic
    fun rectangularLaminarProduct(aspectRatio: Float): Float = JavaFluidFriction.rectangularLaminarProduct(aspectRatio)

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
     *
     * @param radiusRatio the inner radius divided by the outer radius, from 0 up to but excluding 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_laminar_product")
    @JvmStatic
    fun annularLaminarProduct(radiusRatio: Double): Double = JavaFluidFriction.annularLaminarProduct(radiusRatio)

    /**
     * Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
     *
     * @param radiusRatio the inner radius divided by the outer radius, from 0 up to but excluding 1
     * @return the result (friction factor times Reynolds number, no unit)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_laminar_product_f32")
    @JvmStatic
    fun annularLaminarProduct(radiusRatio: Float): Float = JavaFluidFriction.annularLaminarProduct(radiusRatio)

    /**
     * Turns the width and height of a rectangular duct into its hydraulic diameter.
     *
     * @param width the width in m
     * @param height the height in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_hydraulic_diameter")
    @JvmStatic
    fun rectangularHydraulicDiameter(width: Double, height: Double): Double = JavaFluidFriction.rectangularHydraulicDiameter(width, height)

    /**
     * Turns the width and height of a rectangular duct into its hydraulic diameter.
     *
     * @param width the width in m
     * @param height the height in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_hydraulic_diameter_f32")
    @JvmStatic
    fun rectangularHydraulicDiameter(width: Float, height: Float): Float = JavaFluidFriction.rectangularHydraulicDiameter(width, height)

    /**
     * Gives the hydraulic diameter of the space between concentric round walls.
     *
     * @param innerRadius the inner radius in m
     * @param outerRadius the outer radius in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_hydraulic_diameter")
    @JvmStatic
    fun annularHydraulicDiameter(innerRadius: Double, outerRadius: Double): Double = JavaFluidFriction.annularHydraulicDiameter(innerRadius, outerRadius)

    /**
     * Gives the hydraulic diameter of the space between concentric round walls.
     *
     * @param innerRadius the inner radius in m
     * @param outerRadius the outer radius in m
     * @return the result (hydraulic diameter in m)
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_hydraulic_diameter_f32")
    @JvmStatic
    fun annularHydraulicDiameter(innerRadius: Float, outerRadius: Float): Float = JavaFluidFriction.annularHydraulicDiameter(innerRadius, outerRadius)

    /**
     * Propagates the standard deviations of the inputs of `colebrook` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_colebrook_u")
    @JvmStatic
    fun colebrook(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.colebrook(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `colebrook` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_colebrook_propagate")
    @JvmStatic
    fun colebrookPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.colebrookPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `colebrook` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_colebrook_propagate_f32")
    @JvmStatic
    fun colebrookPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.colebrookPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `clamond` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_clamond_u")
    @JvmStatic
    fun clamond(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.clamond(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `clamond` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_clamond_propagate")
    @JvmStatic
    fun clamondPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.clamondPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `clamond` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_clamond_propagate_f32")
    @JvmStatic
    fun clamondPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.clamondPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `moody` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_moody_u")
    @JvmStatic
    fun moody(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.moody(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `moody` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_moody_propagate")
    @JvmStatic
    fun moodyPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.moodyPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `moody` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_moody_propagate_f32")
    @JvmStatic
    fun moodyPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.moodyPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `alshul1952` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_alshul_1952_u")
    @JvmStatic
    fun alshul1952(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.alshul1952(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `alshul1952` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_alshul_1952_propagate")
    @JvmStatic
    fun alshul1952Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.alshul1952Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `alshul1952` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_alshul_1952_propagate_f32")
    @JvmStatic
    fun alshul1952Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.alshul1952Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `wood1966` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_wood_1966_u")
    @JvmStatic
    fun wood1966(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.wood1966(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `wood1966` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_wood_1966_propagate")
    @JvmStatic
    fun wood1966Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.wood1966Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `wood1966` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_wood_1966_propagate_f32")
    @JvmStatic
    fun wood1966Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.wood1966Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `churchill1973` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1973_u")
    @JvmStatic
    fun churchill1973(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.churchill1973(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `churchill1973` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1973_propagate")
    @JvmStatic
    fun churchill1973Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.churchill1973Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `churchill1973` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1973_propagate_f32")
    @JvmStatic
    fun churchill1973Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.churchill1973Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `eck1973` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_eck_1973_u")
    @JvmStatic
    fun eck1973(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.eck1973(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `eck1973` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_eck_1973_propagate")
    @JvmStatic
    fun eck1973Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.eck1973Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `eck1973` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_eck_1973_propagate_f32")
    @JvmStatic
    fun eck1973Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.eck1973Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `jain1976` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_jain_1976_u")
    @JvmStatic
    fun jain1976(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.jain1976(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `jain1976` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_jain_1976_propagate")
    @JvmStatic
    fun jain1976Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.jain1976Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `jain1976` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_jain_1976_propagate_f32")
    @JvmStatic
    fun jain1976Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.jain1976Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `swameeJain1976` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_swamee_jain_1976_u")
    @JvmStatic
    fun swameeJain1976(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.swameeJain1976(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `swameeJain1976` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_swamee_jain_1976_propagate")
    @JvmStatic
    fun swameeJain1976Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.swameeJain1976Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `swameeJain1976` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_swamee_jain_1976_propagate_f32")
    @JvmStatic
    fun swameeJain1976Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.swameeJain1976Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `churchill1977` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1977_u")
    @JvmStatic
    fun churchill1977(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.churchill1977(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `churchill1977` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1977_propagate")
    @JvmStatic
    fun churchill1977Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.churchill1977Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `churchill1977` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_churchill_1977_propagate_f32")
    @JvmStatic
    fun churchill1977Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.churchill1977Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `chen1979` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_chen_1979_u")
    @JvmStatic
    fun chen1979(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.chen1979(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `chen1979` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_chen_1979_propagate")
    @JvmStatic
    fun chen1979Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.chen1979Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `chen1979` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_chen_1979_propagate_f32")
    @JvmStatic
    fun chen1979Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.chen1979Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `round1980` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_round_1980_u")
    @JvmStatic
    fun round1980(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.round1980(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `round1980` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_round_1980_propagate")
    @JvmStatic
    fun round1980Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.round1980Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `round1980` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_round_1980_propagate_f32")
    @JvmStatic
    fun round1980Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.round1980Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `shacham1980` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_shacham_1980_u")
    @JvmStatic
    fun shacham1980(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.shacham1980(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `shacham1980` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_shacham_1980_propagate")
    @JvmStatic
    fun shacham1980Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.shacham1980Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `shacham1980` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_shacham_1980_propagate_f32")
    @JvmStatic
    fun shacham1980Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.shacham1980Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `barr1981` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_barr_1981_u")
    @JvmStatic
    fun barr1981(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.barr1981(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `barr1981` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_barr_1981_propagate")
    @JvmStatic
    fun barr1981Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.barr1981Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `barr1981` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_barr_1981_propagate_f32")
    @JvmStatic
    fun barr1981Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.barr1981Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `zigrangSylvester1` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_1_u")
    @JvmStatic
    fun zigrangSylvester1(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.zigrangSylvester1(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `zigrangSylvester1` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_1_propagate")
    @JvmStatic
    fun zigrangSylvester1Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.zigrangSylvester1Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `zigrangSylvester1` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_1_propagate_f32")
    @JvmStatic
    fun zigrangSylvester1Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.zigrangSylvester1Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `zigrangSylvester2` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_2_u")
    @JvmStatic
    fun zigrangSylvester2(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.zigrangSylvester2(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `zigrangSylvester2` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_2_propagate")
    @JvmStatic
    fun zigrangSylvester2Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.zigrangSylvester2Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `zigrangSylvester2` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_zigrang_sylvester_2_propagate_f32")
    @JvmStatic
    fun zigrangSylvester2Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.zigrangSylvester2Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `haaland` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_haaland_u")
    @JvmStatic
    fun haaland(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.haaland(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `haaland` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_haaland_propagate")
    @JvmStatic
    fun haalandPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.haalandPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `haaland` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_haaland_propagate_f32")
    @JvmStatic
    fun haalandPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.haalandPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `serghides1` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_1_u")
    @JvmStatic
    fun serghides1(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.serghides1(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `serghides1` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_1_propagate")
    @JvmStatic
    fun serghides1Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.serghides1Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `serghides1` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_1_propagate_f32")
    @JvmStatic
    fun serghides1Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.serghides1Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `serghides2` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_2_u")
    @JvmStatic
    fun serghides2(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.serghides2(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `serghides2` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_2_propagate")
    @JvmStatic
    fun serghides2Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.serghides2Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `serghides2` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_serghides_2_propagate_f32")
    @JvmStatic
    fun serghides2Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.serghides2Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `tsal1989` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_tsal_1989_u")
    @JvmStatic
    fun tsal1989(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.tsal1989(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `tsal1989` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_tsal_1989_propagate")
    @JvmStatic
    fun tsal1989Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.tsal1989Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `tsal1989` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_tsal_1989_propagate_f32")
    @JvmStatic
    fun tsal1989Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.tsal1989Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `manadilli1997` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_manadilli_1997_u")
    @JvmStatic
    fun manadilli1997(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.manadilli1997(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `manadilli1997` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_manadilli_1997_propagate")
    @JvmStatic
    fun manadilli1997Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.manadilli1997Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `manadilli1997` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_manadilli_1997_propagate_f32")
    @JvmStatic
    fun manadilli1997Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.manadilli1997Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `romeo2002` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_romeo_2002_u")
    @JvmStatic
    fun romeo2002(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.romeo2002(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `romeo2002` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_romeo_2002_propagate")
    @JvmStatic
    fun romeo2002Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.romeo2002Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `romeo2002` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_romeo_2002_propagate_f32")
    @JvmStatic
    fun romeo2002Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.romeo2002Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `sonnadGoudar2006` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_sonnad_goudar_2006_u")
    @JvmStatic
    fun sonnadGoudar2006(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.sonnadGoudar2006(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `sonnadGoudar2006` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_sonnad_goudar_2006_propagate")
    @JvmStatic
    fun sonnadGoudar2006Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.sonnadGoudar2006Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `sonnadGoudar2006` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_sonnad_goudar_2006_propagate_f32")
    @JvmStatic
    fun sonnadGoudar2006Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.sonnadGoudar2006Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `raoKumar2007` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rao_kumar_2007_u")
    @JvmStatic
    fun raoKumar2007(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.raoKumar2007(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `raoKumar2007` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rao_kumar_2007_propagate")
    @JvmStatic
    fun raoKumar2007Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.raoKumar2007Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `raoKumar2007` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rao_kumar_2007_propagate_f32")
    @JvmStatic
    fun raoKumar2007Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.raoKumar2007Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `buzzelli2008` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_buzzelli_2008_u")
    @JvmStatic
    fun buzzelli2008(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.buzzelli2008(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `buzzelli2008` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_buzzelli_2008_propagate")
    @JvmStatic
    fun buzzelli2008Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.buzzelli2008Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `buzzelli2008` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_buzzelli_2008_propagate_f32")
    @JvmStatic
    fun buzzelli2008Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.buzzelli2008Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `avciKaragoz2009` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_avci_karagoz_2009_u")
    @JvmStatic
    fun avciKaragoz2009(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.avciKaragoz2009(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `avciKaragoz2009` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_avci_karagoz_2009_propagate")
    @JvmStatic
    fun avciKaragoz2009Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.avciKaragoz2009Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `avciKaragoz2009` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_avci_karagoz_2009_propagate_f32")
    @JvmStatic
    fun avciKaragoz2009Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.avciKaragoz2009Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `papaevangelo2010` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_papaevangelo_2010_u")
    @JvmStatic
    fun papaevangelo2010(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.papaevangelo2010(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `papaevangelo2010` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_papaevangelo_2010_propagate")
    @JvmStatic
    fun papaevangelo2010Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.papaevangelo2010Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `papaevangelo2010` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_papaevangelo_2010_propagate_f32")
    @JvmStatic
    fun papaevangelo2010Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.papaevangelo2010Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `brkic2011_1` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_1_u")
    @JvmStatic
    fun brkic2011_1(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.brkic2011_1(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `brkic2011_1` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_1_propagate")
    @JvmStatic
    fun brkic2011_1Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.brkic2011_1Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `brkic2011_1` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_1_propagate_f32")
    @JvmStatic
    fun brkic2011_1Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.brkic2011_1Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `brkic2011_2` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_2_u")
    @JvmStatic
    fun brkic2011_2(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.brkic2011_2(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `brkic2011_2` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_2_propagate")
    @JvmStatic
    fun brkic2011_2Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.brkic2011_2Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `brkic2011_2` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_brkic_2011_2_propagate_f32")
    @JvmStatic
    fun brkic2011_2Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.brkic2011_2Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `fang2011` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_fang_2011_u")
    @JvmStatic
    fun fang2011(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.fang2011(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `fang2011` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_fang_2011_propagate")
    @JvmStatic
    fun fang2011Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.fang2011Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `fang2011` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_fang_2011_propagate_f32")
    @JvmStatic
    fun fang2011Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.fang2011Propagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `frictionFactor` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_u")
    @JvmStatic
    fun frictionFactor(re: Measured, ed: Measured): Uncertain = JavaFluidFriction.frictionFactor(re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `frictionFactor` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_propagate")
    @JvmStatic
    fun frictionFactorPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.frictionFactorPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `frictionFactor` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_propagate_f32")
    @JvmStatic
    fun frictionFactorPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.frictionFactorPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `laminar` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_laminar_u")
    @JvmStatic
    fun laminar(re: Measured): Uncertain = JavaFluidFriction.laminar(re.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `laminar` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_laminar_propagate")
    @JvmStatic
    fun laminarPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.laminarPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `laminar` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_laminar_propagate_f32")
    @JvmStatic
    fun laminarPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.laminarPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `blasius` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_blasius_u")
    @JvmStatic
    fun blasius(re: Measured): Uncertain = JavaFluidFriction.blasius(re.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `blasius` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_blasius_propagate")
    @JvmStatic
    fun blasiusPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.blasiusPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `blasius` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_blasius_propagate_f32")
    @JvmStatic
    fun blasiusPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.blasiusPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `prandtlVonKarmanNikuradse` through the C function.
     *
     * @param re the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_prandtl_von_karman_nikuradse_u")
    @JvmStatic
    fun prandtlVonKarmanNikuradse(re: Measured): Uncertain = JavaFluidFriction.prandtlVonKarmanNikuradse(re.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `prandtlVonKarmanNikuradse` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_prandtl_von_karman_nikuradse_propagate")
    @JvmStatic
    fun prandtlVonKarmanNikuradsePropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.prandtlVonKarmanNikuradsePropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `prandtlVonKarmanNikuradse` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_prandtl_von_karman_nikuradse_propagate_f32")
    @JvmStatic
    fun prandtlVonKarmanNikuradsePropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.prandtlVonKarmanNikuradsePropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `vonKarman` through the C function.
     *
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_von_karman_u")
    @JvmStatic
    fun vonKarman(ed: Measured): Uncertain = JavaFluidFriction.vonKarman(ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `vonKarman` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_von_karman_propagate")
    @JvmStatic
    fun vonKarmanPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.vonKarmanPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `vonKarman` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_von_karman_propagate_f32")
    @JvmStatic
    fun vonKarmanPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.vonKarmanPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `darcyWeisbach` through the C function.
     *
     * @param fd the input with its standard deviation, in the unit of the plain call
     * @param l the input with its standard deviation, in the unit of the plain call
     * @param d the input with its standard deviation, in the unit of the plain call
     * @param rho the input with its standard deviation, in the unit of the plain call
     * @param v the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_darcy_weisbach_u")
    @JvmStatic
    fun darcyWeisbach(fd: Measured, l: Measured, d: Measured, rho: Measured, v: Measured): Uncertain = JavaFluidFriction.darcyWeisbach(fd.toJava(), l.toJava(), d.toJava(), rho.toJava(), v.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `darcyWeisbach` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_darcy_weisbach_propagate")
    @JvmStatic
    fun darcyWeisbachPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.darcyWeisbachPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `darcyWeisbach` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_darcy_weisbach_propagate_f32")
    @JvmStatic
    fun darcyWeisbachPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.darcyWeisbachPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `onePhaseDp` through the C function.
     *
     * @param m the input with its standard deviation, in the unit of the plain call
     * @param rho the input with its standard deviation, in the unit of the plain call
     * @param mu the input with its standard deviation, in the unit of the plain call
     * @param d the input with its standard deviation, in the unit of the plain call
     * @param roughness the input with its standard deviation, in the unit of the plain call
     * @param l the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_one_phase_dp_u")
    @JvmStatic
    fun onePhaseDp(m: Measured, rho: Measured, mu: Measured, d: Measured, roughness: Measured = Measured(0.0), l: Measured): Uncertain = JavaFluidFriction.onePhaseDp(m.toJava(), rho.toJava(), mu.toJava(), d.toJava(), roughness.toJava(), l.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `onePhaseDp` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_one_phase_dp_propagate")
    @JvmStatic
    fun onePhaseDpPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.onePhaseDpPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `onePhaseDp` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_one_phase_dp_propagate_f32")
    @JvmStatic
    fun onePhaseDpPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.onePhaseDpPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `rectangularLaminarProduct` through the C function.
     *
     * @param aspectRatio the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_laminar_product_u")
    @JvmStatic
    fun rectangularLaminarProduct(aspectRatio: Measured): Uncertain = JavaFluidFriction.rectangularLaminarProduct(aspectRatio.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `rectangularLaminarProduct` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_laminar_product_propagate")
    @JvmStatic
    fun rectangularLaminarProductPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.rectangularLaminarProductPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `rectangularLaminarProduct` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_laminar_product_propagate_f32")
    @JvmStatic
    fun rectangularLaminarProductPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.rectangularLaminarProductPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `annularLaminarProduct` through the C function.
     *
     * @param radiusRatio the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_laminar_product_u")
    @JvmStatic
    fun annularLaminarProduct(radiusRatio: Measured): Uncertain = JavaFluidFriction.annularLaminarProduct(radiusRatio.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `annularLaminarProduct` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_laminar_product_propagate")
    @JvmStatic
    fun annularLaminarProductPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.annularLaminarProductPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `annularLaminarProduct` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_laminar_product_propagate_f32")
    @JvmStatic
    fun annularLaminarProductPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.annularLaminarProductPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `rectangularHydraulicDiameter` through the C function.
     *
     * @param width the input with its standard deviation, in the unit of the plain call
     * @param height the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_hydraulic_diameter_u")
    @JvmStatic
    fun rectangularHydraulicDiameter(width: Measured, height: Measured): Uncertain = JavaFluidFriction.rectangularHydraulicDiameter(width.toJava(), height.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `rectangularHydraulicDiameter` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_hydraulic_diameter_propagate")
    @JvmStatic
    fun rectangularHydraulicDiameterPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.rectangularHydraulicDiameterPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `rectangularHydraulicDiameter` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_rectangular_hydraulic_diameter_propagate_f32")
    @JvmStatic
    fun rectangularHydraulicDiameterPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.rectangularHydraulicDiameterPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `annularHydraulicDiameter` through the C function.
     *
     * @param innerRadius the input with its standard deviation, in the unit of the plain call
     * @param outerRadius the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_hydraulic_diameter_u")
    @JvmStatic
    fun annularHydraulicDiameter(innerRadius: Measured, outerRadius: Measured): Uncertain = JavaFluidFriction.annularHydraulicDiameter(innerRadius.toJava(), outerRadius.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `annularHydraulicDiameter` with arrays (double precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_hydraulic_diameter_propagate")
    @JvmStatic
    fun annularHydraulicDiameterPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.annularHydraulicDiameterPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `annularHydraulicDiameter` with arrays (float precision).
     *
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_annular_hydraulic_diameter_propagate_f32")
    @JvmStatic
    fun annularHydraulicDiameterPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.annularHydraulicDiameterPropagate(x, stdDev, correlation).toKotlin()

    /**
     * Propagates the standard deviations of the inputs of `frictionFactorWith` through the C function.
     *
     * @param method the method to use
     * @param re the input with its standard deviation, in the unit of the plain call
     * @param ed the input with its standard deviation, in the unit of the plain call
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_with_u")
    @JvmStatic
    fun frictionFactorWith(method: Method, re: Measured, ed: Measured): Uncertain = JavaFluidFriction.frictionFactorWith(method, re.toJava(), ed.toJava()).toKotlin()

    /**
     * Propagates standard deviations through `frictionFactorWith` with arrays (double precision).
     *
     * @param method the method to use
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_with_propagate")
    @JvmStatic
    fun frictionFactorWithPropagate(method: Method, x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): Uncertain = JavaFluidFriction.frictionFactorWithPropagate(method, x, stdDev, correlation).toKotlin()

    /**
     * Propagates standard deviations through `frictionFactorWith` with arrays (float precision).
     *
     * @param method the method to use
     * @param x the inputs in the order of the plain call
     * @param stdDev the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the nominal result, its standard deviation, the gradient and any warnings
     * @throws FluidFrictionException when the C library rejects the input or has no value
     */
    @Wraps("rm_friction_friction_factor_with_propagate_f32")
    @JvmStatic
    fun frictionFactorWithPropagate(method: Method, x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>? = null): Uncertain = JavaFluidFriction.frictionFactorWithPropagate(method, x, stdDev, correlation).toKotlin()
}
