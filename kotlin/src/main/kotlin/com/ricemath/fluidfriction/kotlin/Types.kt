// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.fluidfriction.kotlin

import com.ricemath.fluidfriction.Measured as JavaMeasured
import com.ricemath.fluidfriction.UncertainResult as JavaUncertainResult

/** The reason of an error: see [FluidFrictionException.kind]. */
typealias ErrorKind = com.ricemath.fluidfriction.ErrorKind

/** The exception of a call that the C library rejects. */
typealias FluidFrictionException = com.ricemath.fluidfriction.FluidFrictionException

/** One of the correlations for the friction factor. */
typealias Method = com.ricemath.fluidfriction.Method

/** Names the C function that a wrapper function calls. The coverage test reads it. */
@Target(AnnotationTarget.FUNCTION)
@Retention(AnnotationRetention.RUNTIME)
annotation class Wraps(val cName: String)

/**
 * A measured number.
 *
 * @property value the value
 * @property stdDev the standard deviation, 0 or more, 0 for an exact number
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    internal fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)
}

/**
 * A warning of a call.
 *
 * @property kind the name of the warning, for example near_limit
 * @property input the name of the input that the warning is about, or an empty text
 */
data class Warning(val kind: String, val input: String)

/**
 * The result of a call with measured numbers.
 *
 * @property value the nominal value, NaN when the output is not available
 * @property stdDev the standard deviation, NaN when the output is not available
 * @property gradient the partial derivative of the result for each input
 * @property warnings the warnings of the call
 * @property output the name of the output
 * @property reason why the output is not available, or null
 */
data class Uncertain(
    val value: Double,
    val stdDev: Double,
    val gradient: List<Double>,
    val warnings: List<Warning>,
    val output: String,
    val reason: String?,
) {
    /** True when the output has a value. */
    val available: Boolean get() = reason == null

    /** The warnings as one text, or an empty text when there is none. */
    val note: String
        get() = warnings.joinToString("; ") {
            if (it.input.isEmpty()) it.kind else it.kind + " (" + it.input + ")"
        }
}

internal fun JavaUncertainResult.toKotlin(): Uncertain = Uncertain(
    nominal(),
    deviation(),
    grad().toList(),
    warnings().map { Warning(it.kind(), it.input()) },
    output(),
    reason(),
)
