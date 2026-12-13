corr = [
 ("moody","Moody (1947)","4000 to 100 million; roughness 0 to below 0.01","1947 to 1973"),
 ("alshul_1952","Alshul (1952)",None,"1947 to 1973"),
 ("wood_1966","Wood (1966)","4000 to 50 million; roughness 0.00001 to 0.04","1947 to 1973"),
 ("churchill_1973","Churchill (1973)",None,"1947 to 1973"),
 ("eck_1973","Eck (1973)",None,"1947 to 1973"),
 ("jain_1976","Jain (1976)","5000 to 10 million; roughness 0.00004 to 0.05","1976 to 1980"),
 ("swamee_jain_1976","Swamee and Jain (1976)","5000 to 100 million; roughness 0.000001 to 0.05","1976 to 1980"),
 ("churchill_1977","Churchill (1977)",None,"1976 to 1980"),
 ("chen_1979","Chen (1979)","4000 to 400 million; roughness 0.0000001 to 0.05","1976 to 1980"),
 ("round_1980","Round (1980)","4000 to 400 million; roughness 0 to 0.05","1976 to 1980"),
 ("shacham_1980","Shacham (1980)","4000 to 400 million","1980 to 1983"),
 ("barr_1981","Barr (1981)",None,"1980 to 1983"),
 ("zigrang_sylvester_1","Zigrang and Sylvester (1982), first formula","4000 to 100 million; roughness 0.00004 to 0.05","1980 to 1983"),
 ("zigrang_sylvester_2","Zigrang and Sylvester (1982), second formula","4000 to 100 million; roughness 0.00004 to 0.05","1980 to 1983"),
 ("haaland","Haaland (1983)","4000 to 100 million; roughness 0.000001 to 0.05","1980 to 1983"),
 ("serghides_1","Serghides (1984), first formula",None,"1984 to 2002"),
 ("serghides_2","Serghides (1984), second formula",None,"1984 to 2002"),
 ("tsal_1989","Tsal (1989)","4000 to 100 million; roughness 0 to 0.05","1984 to 2002"),
 ("manadilli_1997","Manadilli (1997)","5245 to 100 million; roughness 0 to 0.05","1984 to 2002"),
 ("romeo_2002","Romeo (2002)","3000 to 150 million; roughness 0 to 0.05","1984 to 2002"),
 ("sonnad_goudar_2006","Sonnad and Goudar (2006)","4000 to 100 million; roughness 0.000001 to 0.05","2006 to 2009"),
 ("rao_kumar_2007","Rao and Kumar (2007)",None,"2006 to 2009"),
 ("buzzelli_2008","Buzzelli (2008)",None,"2006 to 2009"),
 ("avci_karagoz_2009","Avci and Karagoz (2009)",None,"2006 to 2009"),
 ("papaevangelo_2010","Papaevangelo (2010)","10000 to 10 million; roughness 0.00001 to 0.001","2010 to 2011"),
 ("brkic_2011_1","Brkic (2011), first formula",None,"2010 to 2011"),
 ("brkic_2011_2","Brkic (2011), second formula",None,"2010 to 2011"),
 ("fang_2011","Fang (2011)","3000 to 100 million; roughness 0 to 0.05","2010 to 2011"),
]
out = []
w = out.append
w("# ricemath-fluid-friction\n")
w("LANGLINE\n")
w("## In plain words\n")
w("Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. "
  "This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. "
  "It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. "
  "An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. "
  "For example, you can ask: \"Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?\" "
  "The answer is about 63.4 Pa.\n")
w("## Words to know\n")
terms = [
("Fluid", "A liquid or a gas that flows."),
("Friction factor (Darcy)", "A number with no unit that says how strongly the pipe wall slows the fluid. A bigger number means more rubbing."),
("Reynolds number", "A number with no unit that says how the fluid moves. A small number means slow, smooth layers. A big number means mixed, swirling flow."),
("Laminar flow", "Smooth flow in straight layers. It happens at a small Reynolds number, below 2040 in a round pipe."),
("Turbulent flow", "Swirling, mixed flow. It happens at a big Reynolds number."),
("Roughness", "The height of the small bumps on the inside wall of the pipe, in metres."),
("Relative roughness", "The roughness divided by the pipe diameter. It has no unit."),
("Diameter", "The width of the inside of the pipe, in metres."),
("Pressure drop", "The pressure that the fluid loses as it flows along the pipe, in pascals (Pa)."),
("Density", "The mass of the fluid in one cubic metre, in kg/m3."),
("Dynamic viscosity", "How much the fluid resists flowing, in Pa s. Honey has a high value. Water has a low value."),
("Correlation", "A formula that was fitted to measured data. It gives a good estimate, but not the exact value."),
("Colebrook equation", "The standard equation for the friction factor in turbulent flow. It has no simple closed form, so some functions solve it and others estimate it."),
("Method", "One way to find the friction factor. This library has 34 methods."),
]
for a, b in terms:
    w(f"- **{a}**: {b}")
w("")


def sec(name, plain, inputs, result, fails, method):
    w(f"### {name}\n")
    w(f"**In plain words:** {plain}\n")
    w("**Inputs:**\n")
    for i in inputs:
        w(f"- {i}")
    w("")
    w(f"**Result:** {result}\n")
    w(f"**It fails when:** {fails}\n")
    w(f"**Method:** {method}\n")


RE = "`re`: the Reynolds number. No unit. It must be a finite number greater than 0."
ED = "`ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more."
RES = "The Darcy friction factor, a number with no unit, greater than 0."
F_INV = "`re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`)."
F_NV = " It also fails when the formula gives no positive finite number (error `NoValue`)."
F1 = "`re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`)."
w("## Exact and limiting solutions\n")
sec("laminar", "Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.",
    [RE], RES, F1, "It divides 64 by the Reynolds number.")
sec("colebrook", "Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.",
    [RE, ED], RES, F_INV + F_NV, "It solves the Colebrook equation with the Lambert W function.")
sec("clamond", "Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.",
    [RE, ED], RES, F_INV + F_NV, "It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).")
sec("blasius", "Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.",
    [RE + " The formula was made for 3000 to 200000."], RES + " It ignores the roughness.", F1, "It divides 0.3164 by the fourth root of the Reynolds number.")
sec("prandtl_von_karman_nikuradse", "Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.",
    [RE], RES + " It ignores the roughness.", F1, "It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.")
sec("von_karman", "Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.",
    [ED + " The value 0 gives no result."], RES,
    "`ed` is not a finite number or is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (error `NoValue`).",
    "It uses the von Karman equation, which depends only on the relative roughness.")
for g in ["1947 to 1973", "1976 to 1980", "1980 to 1983", "1984 to 2002", "2006 to 2009", "2010 to 2011"]:
    w(f"## Explicit formulas, {g}\n")
    w("An explicit formula gives the friction factor in one step. It does not repeat any solving.\n")
    for n, who, rng, gr in corr:
        if gr != g:
            continue
        rtxt = f" Best range: {rng}." if rng else " The author gave no range."
        plain = f"Tells you the friction factor for swirling flow in a rough pipe, with the formula of {who}. You need it when you want to compare this formula with others, or to repeat a published result."
        sec(n, plain, [RE + rtxt, ED], RES, F_INV + F_NV, f"It uses the formula of {who}, written as one expression.")
w("## Choosing a method\n")
sec("friction_factor", "Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.",
    [RE, ED], RES, F_INV + F_NV, "It calls `friction_factor_with` with the method `Clamond`.")
sec("friction_factor_with", "Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.",
    ["`method`: one value of `Method`, for example `Method::Moody`.", RE, ED + " The function checks both inputs, even when the method does not use `ed`."],
    RES + " Below the Reynolds number 2040 every method gives the laminar value.", F_INV + F_NV,
    "It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.")
sec("name", "Tells you the short text name of a method, for example for a menu or a report. You call it as `Method::name`.",
    ["`self`: one value of `Method`. The list `Method::ALL` holds all 34 values."], "A fixed text, for example `moody`.", "It never fails.", "It returns a fixed name for each method.")
w("`LAMINAR_TRANSITION_PIPE` is a constant, not a function. Its value is 2040. Below this Reynolds number the flow in a round pipe counts as laminar.\n")
w("## Pressure drop\n")
sec("darcy_weisbach", "Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.",
    ["`fd`: the Darcy friction factor. No unit. It must be finite and greater than 0.", "`l`: the pipe length in m. It must be finite and greater than 0.",
     "`d`: the inside diameter in m. It must be finite and greater than 0.", "`rho`: the fluid density in kg/m3. It must be finite and greater than 0.",
     "`v`: the mean speed in m/s. It must be finite and 0 or more."],
    "The pressure drop in Pa, greater than 0.",
    "`fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (error `InvalidInput`). It also fails when the result is not positive and finite, for example when `v` is 0 (error `NoValue`).",
    "It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.")
sec("one_phase_dp", "Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.",
    ["`m`: the mass flow in kg/s. It must be finite and greater than 0.", "`rho`: the fluid density in kg/m3. It must be finite and greater than 0.",
     "`mu`: the dynamic viscosity in Pa s. It must be finite and greater than 0.", "`d`: the inside diameter in m. It must be finite and greater than 0.",
     "`roughness`: the wall roughness in m (not divided by the diameter). It must be finite and 0 or more. Use 0 for a smooth pipe.",
     "`l`: the pipe length in m. It must be finite and greater than 0."],
    "The pressure drop in Pa, greater than 0.",
    "An input is outside its range (error `InvalidInput`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (error `NoValue`).",
    "It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.")
open("scratch/functions.md", "w").write("\n".join(out) + "\n")
