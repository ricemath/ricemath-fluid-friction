package com.ricemath.fluidfriction.kotlin

import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Modifier
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.system.exitProcess

/** The tests of the Kotlin package. Run with one name: coverage, replay, errors or page. */

private const val EPS64 = 2.220446049250313e-16
private const val EPS32 = 1.1920928955078125e-7
private const val REASON_NO_DATA = "the replay data has no row for it"

private val exercised = mutableSetOf<String>()

private fun ensure(condition: Boolean, message: () -> String) {
    if (!condition) {
        throw AssertionError(message())
    }
}

private fun camel(name: String): String {
    val parts = name.split("_")
    val out = StringBuilder(parts[0])
    for (i in 1 until parts.size) {
        if (parts[i][0].isDigit() && parts[i - 1][0].isDigit()) {
            out.append('_').append(parts[i])
        } else {
            out.append(parts[i][0].uppercaseChar()).append(parts[i].substring(1))
        }
    }
    return out.toString()
}

private fun wrapperMethods() = FluidFriction::class.java.declaredMethods
    .filter { Modifier.isStatic(it.modifiers) && it.getAnnotation(Wraps::class.java) != null }

private fun cNames(): Set<String> = wrapperMethods()
    .map { it.getAnnotation(Wraps::class.java).cName.removePrefix("rm_friction_") }
    .toSet()

private fun headerNames(): Set<String> {
    val pattern = Regex("^[A-Za-z_][\\w *]*?\\brm_friction_(\\w+)\\(", RegexOption.MULTILINE)
    val names = mutableSetOf<String>()
    for (file in listOf("ricemath_fluid_friction.h", "ricemath_fluid_friction_uncertain.h")) {
        val text = Files.readString(Path.of("capi/include", file))
        pattern.findAll(text).forEach { names.add(it.groupValues[1]) }
    }
    return names
}

private fun absentFunctions(): Map<String, String> {
    val map = linkedMapOf<String, String>()
    for (line in Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))) {
        if (line.isBlank()) continue
        val parts = line.split("\t", limit = 2)
        ensure(parts.size == 2 && parts[1].isNotBlank()) { "not-in-this-package.tsv: no reason in '$line'" }
        map[parts[0]] = parts[1]
    }
    return map
}

private fun coverage() {
    val names = headerNames()
    ensure(names.isNotEmpty()) { "the C headers have no function" }
    val wrapped = cNames()
    val absent = absentFunctions()
    val missing = names.filter { it !in wrapped && it !in absent }.sorted()
    ensure(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for: $missing" }
    val stale = (wrapped + absent.keys).filter { it !in names }.sorted()
    ensure(stale.isEmpty()) { "not in the C headers any more: $stale" }
    val both = absent.keys.filter { it in wrapped }
    ensure(both.isEmpty()) { "in not-in-this-package.tsv and in the wrapper: $both" }
    val dir = Path.of("kotlin/src/main/kotlin/com/ricemath/fluidfriction/kotlin")
    Files.list(dir).use { files ->
        files.forEach { f ->
            val head = Files.readAllLines(f).take(3).joinToString("\n")
            ensure("DO NOT EDIT" in head) { "$f has no DO NOT EDIT in its first 3 lines" }
        }
    }
    println("coverage ok: ${names.size} C functions, ${wrapped.size} wrapped, ${absent.size} with a reason")
}

private fun fixtureDir(): Path = Path.of(System.getProperty("ricemath.fixtures", "tests/fixtures"))

private fun rows(dir: Path, file: String): List<List<String>> = Files.readAllLines(dir.resolve(file))
    .filter { !it.startsWith("#") && it.isNotBlank() }
    .drop(1)
    .map { it.split("\t") }

private fun find(name: String, type: Class<*>, arity: Int): java.lang.reflect.Method =
    FluidFriction::class.java.methods.firstOrNull {
        it.name == name && Modifier.isStatic(it.modifiers) && it.parameterCount == arity &&
            it.parameterTypes[0] == type
    } ?: throw AssertionError("no Kotlin function $name")

private fun invoke(m: java.lang.reflect.Method, args: List<Double>): Double? {
    exercised.add(m.name)
    val a = args.map { if (m.parameterTypes[0] == java.lang.Float.TYPE) it.toFloat() as Any else it as Any }
    try {
        return (m.invoke(null, *a.toTypedArray()) as Number).toDouble()
    } catch (e: InvocationTargetException) {
        val cause = e.cause
        if (cause is FluidFrictionException) {
            if (cause.kind() != ErrorKind.NO_VALUE) {
                throw AssertionError(m.name + " " + cause.message)
            }
            return null
        }
        throw e
    }
}

private fun frictionRows(file: String, type: Class<*>, eps: Double): Int {
    var n = 0
    for (r in rows(fixtureDir(), file)) {
        val hasRe = r[1] != "-"
        val hasEd = r[2] != "-"
        val arity = (if (hasRe) 1 else 0) + (if (hasEd) 1 else 0)
        val m = find(camel(r[0]), type, arity)
        val args = if (hasRe && hasEd) listOf(r[1].toDouble(), r[2].toDouble())
        else listOf((if (hasRe) r[1] else r[2]).toDouble())
        val y = invoke(m, args)
        val at = "$file ${r[0]} re=${r[1]} ed=${r[2]}"
        if (r[4] == "-") {
            ensure(y == null) { "$at: expected an error, got $y" }
        } else {
            val o = r[4].toDouble()
            val k = r[7].toDouble()
            ensure(y != null) { "$at: unexpected NO_VALUE" }
            ensure(abs(y!! - o) <= k * eps * abs(o)) { "$at: $y is far from $o" }
            if (r[6] != "-") {
                val x = r[6].toDouble()
                ensure(abs(y - x) <= k * eps * abs(x) + abs(x - o)) { "$at: route X $y" }
            }
        }
        n++
    }
    return n
}

private fun pressureRows(file: String, f32: Boolean): Int {
    val eps = if (f32) EPS32 else EPS64
    var n = 0
    for (r in rows(fixtureDir(), file)) {
        val v = r.map { if (it == "-") Double.NaN else it.toDouble() }
        val dp = v[9]
        val x = v[11]
        val k = v[12]
        exercised.add("onePhaseDp")
        exercised.add("darcyWeisbach")
        val a: Double
        val b: Double
        if (f32) {
            a = FluidFriction.onePhaseDp(
                v[0].toFloat(), v[1].toFloat(), v[2].toFloat(), v[3].toFloat(), v[4].toFloat(), v[5].toFloat(),
            ).toDouble()
            b = FluidFriction.darcyWeisbach(
                v[8].toFloat(), v[5].toFloat(), v[3].toFloat(), v[1].toFloat(), v[6].toFloat(),
            ).toDouble()
        } else {
            a = FluidFriction.onePhaseDp(v[0], v[1], v[2], v[3], v[4], v[5])
            b = FluidFriction.darcyWeisbach(v[8], v[5], v[3], v[1], v[6])
        }
        for (y in listOf(a, b)) {
            ensure(abs(y - dp) <= k * eps * abs(dp)) { "$file row $n: $y vs $dp" }
            ensure(abs(y - x) <= k * eps * abs(x) + abs(x - dp)) { "$file row $n X: $y" }
        }
        n++
    }
    return n
}

private fun close(a: Double, b: Double, rel: Double) = abs(a - b) <= rel * abs(b) + 1e-30

private fun method(name: String, vararg types: Class<*>): java.lang.reflect.Method? =
    FluidFriction::class.java.methods.firstOrNull {
        it.name == name && Modifier.isStatic(it.modifiers) && it.parameterTypes.contentEquals(types)
    }

private fun call(m: java.lang.reflect.Method, vararg args: Any?): Any? {
    exercised.add(m.name)
    try {
        return m.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private fun referenceRows(): Int {
    val dir = Path.of(System.getProperty("ricemath.data", "tests/data"))
    var replayed = 0
    for (line in Files.readAllLines(dir.resolve("uncertain_reference.tsv"))) {
        if (line.startsWith("#") || line.isBlank() || line.startsWith("function\t")) continue
        val f = line.split("\t")
        val name = camel(f[0])
        val one = f[1] == "-" || f[2] == "-"
        val x = if (one) doubleArrayOf((if (f[1] == "-") f[2] else f[1]).toDouble())
        else doubleArrayOf(f[1].toDouble(), f[2].toDouble())
        val over = method(name, *Array<Class<*>>(x.size) { Measured::class.java })
        val plain = method(name, *Array<Class<*>>(x.size) { java.lang.Double.TYPE })
        val prop = method(
            name + "Propagate", DoubleArray::class.java, DoubleArray::class.java,
            Array<DoubleArray>::class.java,
        )
        ensure(over != null && plain != null && prop != null) { "$name: a Kotlin form is missing" }
        val a = call(over!!, *x.map { Measured(it) }.toTypedArray()) as Uncertain
        val b = call(prop!!, x, DoubleArray(x.size), null) as Uncertain
        val nominal = call(plain!!, *x.toTypedArray()) as Double
        val want = f[3].toDouble()
        val w = if (one) doubleArrayOf((if (f[1] == "-") f[5] else f[4]).toDouble())
        else doubleArrayOf(f[4].toDouble(), f[5].toDouble())
        for (r in listOf(a, b)) {
            ensure(close(r.value, want, 1e-9)) { "$line: value ${r.value}" }
            ensure(r.stdDev == 0.0) { "$line: stdDev" }
            ensure(r.value.toRawBits() == nominal.toRawBits()) { "$line: nominal bits" }
            ensure(r.gradient.size == w.size) { "$line: gradient length" }
            for (i in w.indices) {
                ensure(close(r.gradient[i], w[i], 1e-5)) { "$line: gradient $i ${r.gradient[i]}" }
            }
        }
        val sd = DoubleArray(x.size)
        sd[0] = abs(x[0]) * 1e-3
        val s = call(prop, x, sd, null) as Uncertain
        ensure(close(s.stdDev, abs(s.gradient[0]) * sd[0], 1e-9)) { "$line: stdDev from gradient" }
        replayed++
    }
    return replayed
}

private fun replay() {
    val a = frictionRows("friction.tsv", java.lang.Double.TYPE, EPS64)
    val b = frictionRows("friction_f32.tsv", java.lang.Float.TYPE, EPS32)
    val c = pressureRows("pressure.tsv", false)
    val e = pressureRows("pressure_f32.tsv", true)
    ensure(a > 4000 && b > 4000 && c > 100 && e > 100) { "too few rows: $a $b $c $e" }
    val r = referenceRows()
    ensure(r >= 40) { "too few reference rows: $r" }
    val names = wrapperMethods().map { it.name }.toSet().sorted()
    val none = names.filter { it !in exercised }
    none.forEach { println("no replay data: $it ($REASON_NO_DATA)") }
    println("replay ok: $a $b $c $e rows, $r reference rows, ${none.size} functions with no replay data")
}

private fun errors() {
    try {
        FluidFriction.colebrook(re = -1.0, ed = 0.0)
        throw AssertionError("colebrook(-1, 0) did not fail")
    } catch (e: FluidFrictionException) {
        ensure(e.kind() == ErrorKind.INVALID_INPUT) { "kind ${e.kind()}" }
        ensure(e.inputIndex() == 0) { "input ${e.inputIndex()}" }
        ensure(e.kindName() == "invalid_input") { "name ${e.kindName()}" }
    }
    try {
        FluidFriction.colebrook(Measured(1e5, -1.0), Measured(1e-4))
        throw AssertionError("a negative standard deviation did not fail")
    } catch (e: FluidFrictionException) {
        ensure(e.kind() == ErrorKind.BAD_STD_DEV) { "kind ${e.kind()}" }
    }
    try {
        val bad = arrayOf(doubleArrayOf(1.0, 0.5), doubleArrayOf(0.2, 1.0))
        FluidFriction.colebrookPropagate(doubleArrayOf(1e5, 1e-4), doubleArrayOf(1.0, 1e-6), bad)
        throw AssertionError("a bad correlation did not fail")
    } catch (e: FluidFrictionException) {
        ensure(e.kind() == ErrorKind.BAD_CORRELATION) { "kind ${e.kind()}" }
    }
    val withDefault = FluidFriction.onePhaseDp(m = 10.0, rho = 1000.0, mu = 1e-5, d = 0.1, l = 1.0)
    val named = FluidFriction.onePhaseDp(l = 1.0, d = 0.1, mu = 1e-5, rho = 1000.0, m = 10.0, roughness = 0.0)
    ensure(withDefault == named) { "default and named arguments disagree" }
    val plain = FluidFriction.colebrook(1e5, 1e-4)
    val exact = FluidFriction.colebrook(Measured(1e5), Measured(1e-4))
    ensure(plain.toRawBits() == exact.value.toRawBits()) { "plain and measured bits differ" }
    ensure(exact.available && exact.note.isEmpty()) { "an exact result has a note: ${exact.note}" }
    ensure(FluidFriction.colebrook(1e5f, 1e-4f).toRawBits() != 0) { "float form" }
    ensure(FluidFriction.laminar(1000.0) == 0.064) { "laminar" }
    ensure(FluidFriction.methodName(Method.LAMINAR).isNotEmpty() && FluidFriction.methodCount() > 0) { "names" }
    println("errors ok")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    ensure("<!-- package: in preparation -->" !in text) { "the page still says in preparation" }
    for (word in listOf("Maven Central", "Packagist", "NuGet", "Swift Package Index")) {
        ensure(word !in text) { "the page says '$word'" }
    }
    for (section in listOf("## Install", "## Example", "## Functions", "## Release notes")) {
        ensure(Regex("^" + Regex.escape(section) + "\\s*$", RegexOption.MULTILINE).containsMatchIn(text)) {
            "the page has no section '$section'"
        }
    }
    val names = wrapperMethods().map { it.name }.toSet()
    val lost = names.filter { "`$it`" !in text }.sorted()
    ensure(lost.isEmpty()) { "the page has no table line for: $lost" }
    val absent = absentFunctions().keys.filter { "`rm_friction_$it`" !in text }.sorted()
    ensure(absent.isEmpty()) { "the page does not name these absent functions: $absent" }
    println("page ok: ${names.size} functions on the page")
}

fun main(args: Array<String>) {
    val tests = mapOf(
        "coverage" to ::coverage, "replay" to ::replay, "errors" to ::errors, "page" to ::page,
    )
    val test = tests[args.firstOrNull()]
    if (test == null) {
        System.err.println("usage: TestMain coverage|replay|errors|page")
        exitProcess(2)
    }
    test()
}
