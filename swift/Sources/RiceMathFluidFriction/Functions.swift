// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathFluidFriction

/// The functions of the library. Each function calls the C library and does no
/// calculation. Each function has a `Double` form and a `Float` form, and most also have
/// a `Measured` form and a `Propagate` form.
extension FluidFriction {
    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_alshul_1952.
    public static func alshul1952(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_alshul_1952(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_alshul_1952_f32.
    public static func alshul1952(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_alshul_1952_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [alshul_1952_u](#alshul_1952_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_alshul_1952_propagate.
    public static func alshul1952Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_alshul_1952_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [alshul_1952_u](#alshul_1952_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_alshul_1952_propagate_f32.
    public static func alshul1952Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_alshul_1952_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [alshul_1952](#alshul_1952), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_alshul_1952_u.
    public static func alshul1952(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_alshul_1952_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Gives the hydraulic diameter of the space between concentric round walls.
    /// The C function is rm_friction_annular_hydraulic_diameter.
    public static func annularHydraulicDiameter(inner_radius: Double, outer_radius: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_annular_hydraulic_diameter(inner_radius, outer_radius, &out))
        return out
    }

    /// Gives the hydraulic diameter of the space between concentric round walls.
    /// The C function is rm_friction_annular_hydraulic_diameter_f32.
    public static func annularHydraulicDiameter(inner_radius: Float, outer_radius: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_annular_hydraulic_diameter_f32(inner_radius, outer_radius, &out))
        return out
    }

    /// Calls the C function rm_friction_annular_hydraulic_diameter_propagate.
    /// The C function is rm_friction_annular_hydraulic_diameter_propagate.
    public static func annularHydraulicDiameterPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_annular_hydraulic_diameter_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_annular_hydraulic_diameter_propagate_f32.
    /// The C function is rm_friction_annular_hydraulic_diameter_propagate_f32.
    public static func annularHydraulicDiameterPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_annular_hydraulic_diameter_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_annular_hydraulic_diameter_u.
    /// The C function is rm_friction_annular_hydraulic_diameter_u.
    public static func annularHydraulicDiameter(inner_radius: Measured, outer_radius: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_annular_hydraulic_diameter_u(inner_radius.c, outer_radius.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
    /// The C function is rm_friction_annular_laminar_product.
    public static func annularLaminarProduct(radius_ratio: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_annular_laminar_product(radius_ratio, &out))
        return out
    }

    /// Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
    /// The C function is rm_friction_annular_laminar_product_f32.
    public static func annularLaminarProduct(radius_ratio: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_annular_laminar_product_f32(radius_ratio, &out))
        return out
    }

    /// Calls the C function rm_friction_annular_laminar_product_propagate.
    /// The C function is rm_friction_annular_laminar_product_propagate.
    public static func annularLaminarProductPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_annular_laminar_product_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_annular_laminar_product_propagate_f32.
    /// The C function is rm_friction_annular_laminar_product_propagate_f32.
    public static func annularLaminarProductPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_annular_laminar_product_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_annular_laminar_product_u.
    /// The C function is rm_friction_annular_laminar_product_u.
    public static func annularLaminarProduct(radius_ratio: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_annular_laminar_product_u(radius_ratio.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_avci_karagoz_2009.
    public static func avciKaragoz2009(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_avci_karagoz_2009(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_avci_karagoz_2009_f32.
    public static func avciKaragoz2009(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_avci_karagoz_2009_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [avci_karagoz_2009_u](#avci_karagoz_2009_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_avci_karagoz_2009_propagate.
    public static func avciKaragoz2009Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_avci_karagoz_2009_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [avci_karagoz_2009_u](#avci_karagoz_2009_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_avci_karagoz_2009_propagate_f32.
    public static func avciKaragoz2009Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_avci_karagoz_2009_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [avci_karagoz_2009](#avci_karagoz_2009), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_avci_karagoz_2009_u.
    public static func avciKaragoz2009(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_avci_karagoz_2009_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_barr_1981.
    public static func barr1981(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_barr_1981(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_barr_1981_f32.
    public static func barr1981(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_barr_1981_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [barr_1981_u](#barr_1981_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_barr_1981_propagate.
    public static func barr1981Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_barr_1981_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [barr_1981_u](#barr_1981_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_barr_1981_propagate_f32.
    public static func barr1981Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_barr_1981_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [barr_1981](#barr_1981), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_barr_1981_u.
    public static func barr1981(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_barr_1981_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
    /// The C function is rm_friction_blasius.
    public static func blasius(re: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_blasius(re, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
    /// The C function is rm_friction_blasius_f32.
    public static func blasius(re: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_blasius_f32(re, &out))
        return out
    }

    /// Tells you the same result as [blasius_u](#blasius_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_blasius_propagate.
    public static func blasiusPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_blasius_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [blasius_u](#blasius_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_blasius_propagate_f32.
    public static func blasiusPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_blasius_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [blasius](#blasius), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_blasius_u.
    public static func blasius(re: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_blasius_u(re.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_brkic_2011_1.
    public static func brkic20111(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_brkic_2011_1(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_brkic_2011_1_f32.
    public static func brkic20111(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_brkic_2011_1_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [brkic_2011_1_u](#brkic_2011_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_brkic_2011_1_propagate.
    public static func brkic20111Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_brkic_2011_1_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [brkic_2011_1_u](#brkic_2011_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_brkic_2011_1_propagate_f32.
    public static func brkic20111Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_brkic_2011_1_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [brkic_2011_1](#brkic_2011_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_brkic_2011_1_u.
    public static func brkic20111(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_brkic_2011_1_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_brkic_2011_2.
    public static func brkic20112(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_brkic_2011_2(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_brkic_2011_2_f32.
    public static func brkic20112(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_brkic_2011_2_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [brkic_2011_2_u](#brkic_2011_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_brkic_2011_2_propagate.
    public static func brkic20112Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_brkic_2011_2_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [brkic_2011_2_u](#brkic_2011_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_brkic_2011_2_propagate_f32.
    public static func brkic20112Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_brkic_2011_2_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [brkic_2011_2](#brkic_2011_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_brkic_2011_2_u.
    public static func brkic20112(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_brkic_2011_2_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_buzzelli_2008.
    public static func buzzelli2008(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_buzzelli_2008(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_buzzelli_2008_f32.
    public static func buzzelli2008(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_buzzelli_2008_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [buzzelli_2008_u](#buzzelli_2008_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_buzzelli_2008_propagate.
    public static func buzzelli2008Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_buzzelli_2008_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [buzzelli_2008_u](#buzzelli_2008_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_buzzelli_2008_propagate_f32.
    public static func buzzelli2008Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_buzzelli_2008_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [buzzelli_2008](#buzzelli_2008), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_buzzelli_2008_u.
    public static func buzzelli2008(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_buzzelli_2008_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_chen_1979.
    public static func chen1979(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_chen_1979(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_chen_1979_f32.
    public static func chen1979(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_chen_1979_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [chen_1979_u](#chen_1979_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_chen_1979_propagate.
    public static func chen1979Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_chen_1979_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [chen_1979_u](#chen_1979_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_chen_1979_propagate_f32.
    public static func chen1979Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_chen_1979_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [chen_1979](#chen_1979), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_chen_1979_u.
    public static func chen1979(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_chen_1979_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_churchill_1973.
    public static func churchill1973(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_churchill_1973(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_churchill_1973_f32.
    public static func churchill1973(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_churchill_1973_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [churchill_1973_u](#churchill_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_churchill_1973_propagate.
    public static func churchill1973Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_churchill_1973_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [churchill_1973_u](#churchill_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_churchill_1973_propagate_f32.
    public static func churchill1973Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_churchill_1973_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [churchill_1973](#churchill_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_churchill_1973_u.
    public static func churchill1973(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_churchill_1973_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_churchill_1977.
    public static func churchill1977(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_churchill_1977(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_churchill_1977_f32.
    public static func churchill1977(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_churchill_1977_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [churchill_1977_u](#churchill_1977_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_churchill_1977_propagate.
    public static func churchill1977Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_churchill_1977_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [churchill_1977_u](#churchill_1977_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_churchill_1977_propagate_f32.
    public static func churchill1977Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_churchill_1977_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [churchill_1977](#churchill_1977), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_churchill_1977_u.
    public static func churchill1977(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_churchill_1977_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow. It is almost as exact as colebrook and it is faster. It is the best choice for most work.
    /// The C function is rm_friction_clamond.
    public static func clamond(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_clamond(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow. It is almost as exact as colebrook and it is faster. It is the best choice for most work.
    /// The C function is rm_friction_clamond_f32.
    public static func clamond(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_clamond_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [clamond_u](#clamond_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_clamond_propagate.
    public static func clamondPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_clamond_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [clamond_u](#clamond_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_clamond_propagate_f32.
    public static func clamondPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_clamond_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [clamond](#clamond), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_clamond_u.
    public static func clamond(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_clamond_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
    /// The C function is rm_friction_colebrook.
    public static func colebrook(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_colebrook(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
    /// The C function is rm_friction_colebrook_f32.
    public static func colebrook(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_colebrook_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [colebrook_u](#colebrook_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_colebrook_propagate.
    public static func colebrookPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_colebrook_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [colebrook_u](#colebrook_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_colebrook_propagate_f32.
    public static func colebrookPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_colebrook_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [colebrook](#colebrook), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_colebrook_u.
    public static func colebrook(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_colebrook_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
    /// The C function is rm_friction_darcy_weisbach.
    public static func darcyWeisbach(fd: Double, l: Double, d: Double, rho: Double, v: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_darcy_weisbach(fd, l, d, rho, v, &out))
        return out
    }

    /// Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
    /// The C function is rm_friction_darcy_weisbach_f32.
    public static func darcyWeisbach(fd: Float, l: Float, d: Float, rho: Float, v: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_darcy_weisbach_f32(fd, l, d, rho, v, &out))
        return out
    }

    /// Tells you the same result as [darcy_weisbach_u](#darcy_weisbach_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_darcy_weisbach_propagate.
    public static func darcyWeisbachPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_darcy_weisbach_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [darcy_weisbach_u](#darcy_weisbach_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_darcy_weisbach_propagate_f32.
    public static func darcyWeisbachPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_darcy_weisbach_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [darcy_weisbach](#darcy_weisbach), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_darcy_weisbach_u.
    public static func darcyWeisbach(fd: Measured, l: Measured, d: Measured, rho: Measured, v: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_darcy_weisbach_u(fd.c, l.c, d.c, rho.c, v.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_eck_1973.
    public static func eck1973(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_eck_1973(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_eck_1973_f32.
    public static func eck1973(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_eck_1973_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [eck_1973_u](#eck_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_eck_1973_propagate.
    public static func eck1973Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_eck_1973_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [eck_1973_u](#eck_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_eck_1973_propagate_f32.
    public static func eck1973Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_eck_1973_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [eck_1973](#eck_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_eck_1973_u.
    public static func eck1973(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_eck_1973_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_fang_2011.
    public static func fang2011(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_fang_2011(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_fang_2011_f32.
    public static func fang2011(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_fang_2011_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [fang_2011_u](#fang_2011_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_fang_2011_propagate.
    public static func fang2011Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_fang_2011_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [fang_2011_u](#fang_2011_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_fang_2011_propagate_f32.
    public static func fang2011Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_fang_2011_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [fang_2011](#fang_2011), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_fang_2011_u.
    public static func fang2011(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_fang_2011_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
    /// The C function is rm_friction_friction_factor.
    public static func frictionFactor(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_friction_factor(re, ed, &out))
        return out
    }

    /// Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.
    /// The C function is rm_friction_friction_factor_f32.
    public static func frictionFactor(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_friction_factor_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [friction_factor_u](#friction_factor_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_friction_factor_propagate.
    public static func frictionFactorPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_friction_factor_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [friction_factor_u](#friction_factor_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_friction_factor_propagate_f32.
    public static func frictionFactorPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_friction_factor_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [friction_factor](#friction_factor), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_friction_factor_u.
    public static func frictionFactor(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_friction_factor_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
    /// The C function is rm_friction_friction_factor_with.
    public static func frictionFactorWith(method: Method, re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_friction_factor_with(method.rawValue, re, ed, &out))
        return out
    }

    /// Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.
    /// The C function is rm_friction_friction_factor_with_f32.
    public static func frictionFactorWith(method: Method, re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_friction_factor_with_f32(method.rawValue, re, ed, &out))
        return out
    }

    /// Tells you the same result as [friction_factor_with_u](#friction_factor_with_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_friction_factor_with_propagate.
    public static func frictionFactorWithPropagate(method: Method, x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_friction_factor_with_propagate(method.rawValue, a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [friction_factor_with_u](#friction_factor_with_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_friction_factor_with_propagate_f32.
    public static func frictionFactorWithPropagate(method: Method, x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_friction_factor_with_propagate_f32(method.rawValue, a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [friction_factor_with](#friction_factor_with), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_friction_factor_with_u.
    public static func frictionFactorWith(method: Method, re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_friction_factor_with_u(method.rawValue, re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_haaland.
    public static func haaland(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_haaland(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_haaland_f32.
    public static func haaland(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_haaland_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [haaland_u](#haaland_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_haaland_propagate.
    public static func haalandPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_haaland_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [haaland_u](#haaland_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_haaland_propagate_f32.
    public static func haalandPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_haaland_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [haaland](#haaland), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_haaland_u.
    public static func haaland(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_haaland_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_jain_1976.
    public static func jain1976(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_jain_1976(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_jain_1976_f32.
    public static func jain1976(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_jain_1976_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [jain_1976_u](#jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_jain_1976_propagate.
    public static func jain1976Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_jain_1976_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [jain_1976_u](#jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_jain_1976_propagate_f32.
    public static func jain1976Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_jain_1976_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [jain_1976](#jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_jain_1976_u.
    public static func jain1976(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_jain_1976_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
    /// The C function is rm_friction_laminar.
    public static func laminar(re: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_laminar(re, &out))
        return out
    }

    /// Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
    /// The C function is rm_friction_laminar_f32.
    public static func laminar(re: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_laminar_f32(re, &out))
        return out
    }

    /// Tells you the same result as [laminar_u](#laminar_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_laminar_propagate.
    public static func laminarPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_laminar_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [laminar_u](#laminar_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_laminar_propagate_f32.
    public static func laminarPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_laminar_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [laminar](#laminar), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_laminar_u.
    public static func laminar(re: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_laminar_u(re.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_manadilli_1997.
    public static func manadilli1997(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_manadilli_1997(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_manadilli_1997_f32.
    public static func manadilli1997(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_manadilli_1997_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [manadilli_1997_u](#manadilli_1997_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_manadilli_1997_propagate.
    public static func manadilli1997Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_manadilli_1997_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [manadilli_1997_u](#manadilli_1997_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_manadilli_1997_propagate_f32.
    public static func manadilli1997Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_manadilli_1997_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [manadilli_1997](#manadilli_1997), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_manadilli_1997_u.
    public static func manadilli1997(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_manadilli_1997_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_moody.
    public static func moody(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_moody(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_moody_f32.
    public static func moody(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_moody_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [moody_u](#moody_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_moody_propagate.
    public static func moodyPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_moody_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [moody_u](#moody_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_moody_propagate_f32.
    public static func moodyPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_moody_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [moody](#moody), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_moody_u.
    public static func moody(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_moody_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
    /// The C function is rm_friction_one_phase_dp.
    public static func onePhaseDp(m: Double, rho: Double, mu: Double, d: Double, roughness: Double, l: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_one_phase_dp(m, rho, mu, d, roughness, l, &out))
        return out
    }

    /// Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
    /// The C function is rm_friction_one_phase_dp_f32.
    public static func onePhaseDp(m: Float, rho: Float, mu: Float, d: Float, roughness: Float, l: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_one_phase_dp_f32(m, rho, mu, d, roughness, l, &out))
        return out
    }

    /// Tells you the same result as [one_phase_dp_u](#one_phase_dp_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_one_phase_dp_propagate.
    public static func onePhaseDpPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_one_phase_dp_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [one_phase_dp_u](#one_phase_dp_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_one_phase_dp_propagate_f32.
    public static func onePhaseDpPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_one_phase_dp_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [one_phase_dp](#one_phase_dp), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_one_phase_dp_u.
    public static func onePhaseDp(m: Measured, rho: Measured, mu: Measured, d: Measured, roughness: Measured, l: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_one_phase_dp_u(m.c, rho.c, mu.c, d.c, roughness.c, l.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_papaevangelo_2010.
    public static func papaevangelo2010(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_papaevangelo_2010(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_papaevangelo_2010_f32.
    public static func papaevangelo2010(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_papaevangelo_2010_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [papaevangelo_2010_u](#papaevangelo_2010_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_papaevangelo_2010_propagate.
    public static func papaevangelo2010Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_papaevangelo_2010_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [papaevangelo_2010_u](#papaevangelo_2010_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_papaevangelo_2010_propagate_f32.
    public static func papaevangelo2010Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_papaevangelo_2010_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [papaevangelo_2010](#papaevangelo_2010), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_papaevangelo_2010_u.
    public static func papaevangelo2010(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_papaevangelo_2010_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than blasius.
    /// The C function is rm_friction_prandtl_von_karman_nikuradse.
    public static func prandtlVonKarmanNikuradse(re: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_prandtl_von_karman_nikuradse(re, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than blasius.
    /// The C function is rm_friction_prandtl_von_karman_nikuradse_f32.
    public static func prandtlVonKarmanNikuradse(re: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_prandtl_von_karman_nikuradse_f32(re, &out))
        return out
    }

    /// Tells you the same result as [prandtl_von_karman_nikuradse_u](#prandtl_von_karman_nikuradse_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_prandtl_von_karman_nikuradse_propagate.
    public static func prandtlVonKarmanNikuradsePropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_prandtl_von_karman_nikuradse_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [prandtl_von_karman_nikuradse_u](#prandtl_von_karman_nikuradse_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_prandtl_von_karman_nikuradse_propagate_f32.
    public static func prandtlVonKarmanNikuradsePropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_prandtl_von_karman_nikuradse_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_prandtl_von_karman_nikuradse_u.
    public static func prandtlVonKarmanNikuradse(re: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_prandtl_von_karman_nikuradse_u(re.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_rao_kumar_2007.
    public static func raoKumar2007(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_rao_kumar_2007(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_rao_kumar_2007_f32.
    public static func raoKumar2007(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_rao_kumar_2007_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [rao_kumar_2007_u](#rao_kumar_2007_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_rao_kumar_2007_propagate.
    public static func raoKumar2007Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_rao_kumar_2007_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [rao_kumar_2007_u](#rao_kumar_2007_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_rao_kumar_2007_propagate_f32.
    public static func raoKumar2007Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_rao_kumar_2007_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [rao_kumar_2007](#rao_kumar_2007), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_rao_kumar_2007_u.
    public static func raoKumar2007(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_rao_kumar_2007_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Turns the width and height of a rectangular duct into its hydraulic diameter.
    /// The C function is rm_friction_rectangular_hydraulic_diameter.
    public static func rectangularHydraulicDiameter(width: Double, height: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_rectangular_hydraulic_diameter(width, height, &out))
        return out
    }

    /// Turns the width and height of a rectangular duct into its hydraulic diameter.
    /// The C function is rm_friction_rectangular_hydraulic_diameter_f32.
    public static func rectangularHydraulicDiameter(width: Float, height: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_rectangular_hydraulic_diameter_f32(width, height, &out))
        return out
    }

    /// Calls the C function rm_friction_rectangular_hydraulic_diameter_propagate.
    /// The C function is rm_friction_rectangular_hydraulic_diameter_propagate.
    public static func rectangularHydraulicDiameterPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_rectangular_hydraulic_diameter_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_rectangular_hydraulic_diameter_propagate_f32.
    /// The C function is rm_friction_rectangular_hydraulic_diameter_propagate_f32.
    public static func rectangularHydraulicDiameterPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_rectangular_hydraulic_diameter_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_rectangular_hydraulic_diameter_u.
    /// The C function is rm_friction_rectangular_hydraulic_diameter_u.
    public static func rectangularHydraulicDiameter(width: Measured, height: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_rectangular_hydraulic_diameter_u(width.c, height.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
    /// The C function is rm_friction_rectangular_laminar_product.
    public static func rectangularLaminarProduct(aspect_ratio: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_rectangular_laminar_product(aspect_ratio, &out))
        return out
    }

    /// Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
    /// The C function is rm_friction_rectangular_laminar_product_f32.
    public static func rectangularLaminarProduct(aspect_ratio: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_rectangular_laminar_product_f32(aspect_ratio, &out))
        return out
    }

    /// Calls the C function rm_friction_rectangular_laminar_product_propagate.
    /// The C function is rm_friction_rectangular_laminar_product_propagate.
    public static func rectangularLaminarProductPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_rectangular_laminar_product_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_rectangular_laminar_product_propagate_f32.
    /// The C function is rm_friction_rectangular_laminar_product_propagate_f32.
    public static func rectangularLaminarProductPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_rectangular_laminar_product_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Calls the C function rm_friction_rectangular_laminar_product_u.
    /// The C function is rm_friction_rectangular_laminar_product_u.
    public static func rectangularLaminarProduct(aspect_ratio: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_rectangular_laminar_product_u(aspect_ratio.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_romeo_2002.
    public static func romeo2002(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_romeo_2002(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_romeo_2002_f32.
    public static func romeo2002(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_romeo_2002_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [romeo_2002_u](#romeo_2002_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_romeo_2002_propagate.
    public static func romeo2002Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_romeo_2002_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [romeo_2002_u](#romeo_2002_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_romeo_2002_propagate_f32.
    public static func romeo2002Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_romeo_2002_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [romeo_2002](#romeo_2002), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_romeo_2002_u.
    public static func romeo2002(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_romeo_2002_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_round_1980.
    public static func round1980(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_round_1980(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_round_1980_f32.
    public static func round1980(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_round_1980_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [round_1980_u](#round_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_round_1980_propagate.
    public static func round1980Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_round_1980_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [round_1980_u](#round_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_round_1980_propagate_f32.
    public static func round1980Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_round_1980_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [round_1980](#round_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_round_1980_u.
    public static func round1980(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_round_1980_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_serghides_1.
    public static func serghides1(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_serghides_1(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_serghides_1_f32.
    public static func serghides1(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_serghides_1_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [serghides_1_u](#serghides_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_serghides_1_propagate.
    public static func serghides1Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_serghides_1_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [serghides_1_u](#serghides_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_serghides_1_propagate_f32.
    public static func serghides1Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_serghides_1_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [serghides_1](#serghides_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_serghides_1_u.
    public static func serghides1(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_serghides_1_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_serghides_2.
    public static func serghides2(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_serghides_2(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_serghides_2_f32.
    public static func serghides2(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_serghides_2_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [serghides_2_u](#serghides_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_serghides_2_propagate.
    public static func serghides2Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_serghides_2_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [serghides_2_u](#serghides_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_serghides_2_propagate_f32.
    public static func serghides2Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_serghides_2_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [serghides_2](#serghides_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_serghides_2_u.
    public static func serghides2(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_serghides_2_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_shacham_1980.
    public static func shacham1980(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_shacham_1980(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_shacham_1980_f32.
    public static func shacham1980(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_shacham_1980_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [shacham_1980_u](#shacham_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_shacham_1980_propagate.
    public static func shacham1980Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_shacham_1980_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [shacham_1980_u](#shacham_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_shacham_1980_propagate_f32.
    public static func shacham1980Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_shacham_1980_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [shacham_1980](#shacham_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_shacham_1980_u.
    public static func shacham1980(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_shacham_1980_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_sonnad_goudar_2006.
    public static func sonnadGoudar2006(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_sonnad_goudar_2006(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_sonnad_goudar_2006_f32.
    public static func sonnadGoudar2006(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_sonnad_goudar_2006_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [sonnad_goudar_2006_u](#sonnad_goudar_2006_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_sonnad_goudar_2006_propagate.
    public static func sonnadGoudar2006Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_sonnad_goudar_2006_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [sonnad_goudar_2006_u](#sonnad_goudar_2006_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_sonnad_goudar_2006_propagate_f32.
    public static func sonnadGoudar2006Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_sonnad_goudar_2006_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [sonnad_goudar_2006](#sonnad_goudar_2006), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_sonnad_goudar_2006_u.
    public static func sonnadGoudar2006(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_sonnad_goudar_2006_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_swamee_jain_1976.
    public static func swameeJain1976(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_swamee_jain_1976(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_swamee_jain_1976_f32.
    public static func swameeJain1976(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_swamee_jain_1976_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [swamee_jain_1976_u](#swamee_jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_swamee_jain_1976_propagate.
    public static func swameeJain1976Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_swamee_jain_1976_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [swamee_jain_1976_u](#swamee_jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_swamee_jain_1976_propagate_f32.
    public static func swameeJain1976Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_swamee_jain_1976_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [swamee_jain_1976](#swamee_jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_swamee_jain_1976_u.
    public static func swameeJain1976(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_swamee_jain_1976_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_tsal_1989.
    public static func tsal1989(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_tsal_1989(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_tsal_1989_f32.
    public static func tsal1989(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_tsal_1989_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [tsal_1989_u](#tsal_1989_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_tsal_1989_propagate.
    public static func tsal1989Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_tsal_1989_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [tsal_1989_u](#tsal_1989_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_tsal_1989_propagate_f32.
    public static func tsal1989Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_tsal_1989_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [tsal_1989](#tsal_1989), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_tsal_1989_u.
    public static func tsal1989(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_tsal_1989_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
    /// The C function is rm_friction_von_karman.
    public static func vonKarman(ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_von_karman(ed, &out))
        return out
    }

    /// Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
    /// The C function is rm_friction_von_karman_f32.
    public static func vonKarman(ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_von_karman_f32(ed, &out))
        return out
    }

    /// Tells you the same result as [von_karman_u](#von_karman_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_von_karman_propagate.
    public static func vonKarmanPropagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_von_karman_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [von_karman_u](#von_karman_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_von_karman_propagate_f32.
    public static func vonKarmanPropagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_von_karman_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [von_karman](#von_karman), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_von_karman_u.
    public static func vonKarman(ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_von_karman_u(ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_wood_1966.
    public static func wood1966(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_wood_1966(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_wood_1966_f32.
    public static func wood1966(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_wood_1966_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [wood_1966_u](#wood_1966_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_wood_1966_propagate.
    public static func wood1966Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_wood_1966_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [wood_1966_u](#wood_1966_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_wood_1966_propagate_f32.
    public static func wood1966Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_wood_1966_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [wood_1966](#wood_1966), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_wood_1966_u.
    public static func wood1966(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_wood_1966_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_zigrang_sylvester_1.
    public static func zigrangSylvester1(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_zigrang_sylvester_1(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_zigrang_sylvester_1_f32.
    public static func zigrangSylvester1(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_zigrang_sylvester_1_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [zigrang_sylvester_1_u](#zigrang_sylvester_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_zigrang_sylvester_1_propagate.
    public static func zigrangSylvester1Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_zigrang_sylvester_1_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [zigrang_sylvester_1_u](#zigrang_sylvester_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_zigrang_sylvester_1_propagate_f32.
    public static func zigrangSylvester1Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_zigrang_sylvester_1_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [zigrang_sylvester_1](#zigrang_sylvester_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_zigrang_sylvester_1_u.
    public static func zigrangSylvester1(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_zigrang_sylvester_1_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_zigrang_sylvester_2.
    public static func zigrangSylvester2(re: Double, ed: Double) throws -> Double {
        var out: Double = 0
        try check(rm_friction_zigrang_sylvester_2(re, ed, &out))
        return out
    }

    /// Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
    /// The C function is rm_friction_zigrang_sylvester_2_f32.
    public static func zigrangSylvester2(re: Float, ed: Float) throws -> Float {
        var out: Float = 0
        try check(rm_friction_zigrang_sylvester_2_f32(re, ed, &out))
        return out
    }

    /// Tells you the same result as [zigrang_sylvester_2_u](#zigrang_sylvester_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_zigrang_sylvester_2_propagate.
    public static func zigrangSylvester2Propagate(x: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> Uncertain<Double> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_zigrang_sylvester_2_propagate(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [zigrang_sylvester_2_u](#zigrang_sylvester_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.
    /// The C function is rm_friction_zigrang_sylvester_2_propagate_f32.
    public static func zigrangSylvester2Propagate(x: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> Uncertain<Float> {
        try propagate(x, stdDev, correlation) { a, b, c, d, e, f, g, h in
            rm_friction_zigrang_sylvester_2_propagate_f32(a, b, c, d, e, f, g, h)
        }
    }

    /// Tells you the same result as [zigrang_sylvester_2](#zigrang_sylvester_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.
    /// The C function is rm_friction_zigrang_sylvester_2_u.
    public static func zigrangSylvester2(re: Measured, ed: Measured) throws -> Uncertain<Double> {
        var out = rm_measured_out()
        var detail: UnsafePointer<CChar>?
        let status = rm_friction_zigrang_sylvester_2_u(re.c, ed.c, &out, &detail)
        return try measuredResult(status, out, detail)
    }
}
