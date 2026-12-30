# Provenance

Code sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| fluids (Caleb Bell), `fluids/friction.py` | git commit `7737f7051109d4de62cfccfc38af37a9214c3103` | MIT (notice in `NOTICE`) | source, docstrings | the formulas, constants, stated ranges (table `fmethods` and docstring notes) and reference lists of the friction factor functions; the behaviour to match; route X calls these functions |
| fluids, `tests/test_friction.py` | same commit | MIT | source | test inputs only (the Colebrook input `Re = 104800000000, eD = 2.55e-08` of `test_Colebrook_hard_regimes`) |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (route O), imported by `tools/oracle/gen_fixtures.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the formulas in the generator (tolerance factor k) |
| Papers of the correlations (Colebrook 1939, Moody 1947, Churchill 1973 and 1977, Haaland 1983, Clamond 2009, Winning and Coole 2013 and the others in `spec/*.yaml`) | as published | not code | text | the formulas; none of them was read for the seed (`read: via` fluids) |
| Fritsch, Shafer and Crowley 1973; Winitzki 2003 (Lambert W iteration and start value) | as published | not code | text | `src/lambert.rs`; written from the formulas as commonly given; not read (`read: none`) |
<!-- parts -->

The Rust code is written new from the formula of each spec. fluids is a reference for the formula, the
behaviour and the oracle, not a text to translate line by line.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code, the source of Boost. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of Boost while writing this repository.

## Citation table

Each spec in `spec/` records its citations. A spec citation that no one read has `read: via` or `read: none`, and the not-read marker `not read: no locator`. For first-principles duct derivations, `read: none` uses `locator: missing`. No locator is invented. The specs record fluids by Caleb Bell (MIT), `fluids/friction.py`, commit `7737f7051109d4de62cfccfc38af37a9214c3103`, as `read: direct`, with each function's docstring and code as locator. The papers below are `read: via` fluids; their source texts were not read.

| Citation | Spec | Read | Locator |
|---|---|---|---|
| Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7 | [spec/alshul_1952.yaml](spec/alshul_1952.yaml) | via | not read: no locator |
| Avci, Atakan, and Irfan Karagoz. 'A Novel Explicit Equation for Friction Factor in Smooth and Rough Pipes.' Journal of Fluids Engineering 131, no. 6 (2009): 061203. doi:10.1115/1.3129132. | [spec/avci_karagoz_2009.yaml](spec/avci_karagoz_2009.yaml) | via | not read: no locator |
| Barr, Dih, and Colebrook White. 'Technical Note. Solutions Of The Colebrook-White Function For Resistance To Uniform Turbulent Flow.' ICE Proceedings 71, no. 2 (January 6, 1981): 529-35. doi:10.1680/iicep.1981.1895. | [spec/barr_1981.yaml](spec/barr_1981.yaml) | via | not read: no locator |
| Blasius, H.'Das Aehnlichkeitsgesetz bei Reibungsvorgängen in Flüssigkeiten.' In Mitteilungen über Forschungsarbeiten auf dem Gebiete des Ingenieurwesens, edited by Verein deutscher Ingenieure, 1-41. Berlin, Heidelberg: Springer Berlin Heidelberg, 1913. http://rd.springer.com/chapter/10.1007/978-3-662-02239-9_1. | [spec/blasius.yaml](spec/blasius.yaml) | via | not read: no locator |
| Hager, W. H. 'Blasius: A Life in Research and Education.' In Experiments in Fluids, 566-571, 2003. | [spec/blasius.yaml](spec/blasius.yaml) | via | not read: no locator |
| Brkic, Dejan. 'Review of Explicit Approximations to the Colebrook Relation for Flow Friction.' Journal of Petroleum Science and Engineering 77, no. 1 (April 2011): 34-48. doi:10.1016/j.petrol.2011.02.006. | [spec/brkic_2011_1.yaml](spec/brkic_2011_1.yaml) | via | not read: no locator |
| Buzzelli, D.: Calculating friction in one step. Mach. Des. 80, 54-55 (2008) | [spec/buzzelli_2008.yaml](spec/buzzelli_2008.yaml) | via | not read: no locator |
| Chen, Ning Hsing. 'An Explicit Equation for Friction Factor in Pipe.' Industrial & Engineering Chemistry Fundamentals 18, no. 3 (August 1, 1979): 296-97. doi:10.1021/i160071a019. | [spec/chen_1979.yaml](spec/chen_1979.yaml) | via | not read: no locator |
| Churchill, Stuart W. 'Empirical Expressions for the Shear Stress in Turbulent Flow in Commercial Pipe.' AIChE Journal 19, no. 2 (March 1, 1973): 375-76. doi:10.1002/aic.690190228. | [spec/churchill_1973.yaml](spec/churchill_1973.yaml) | via | not read: no locator |
| Churchill, S.W.: Friction factor equation spans all fluid flow regimes. Chem. Eng. J. 91, 91-92 (1977) | [spec/churchill_1977.yaml](spec/churchill_1977.yaml) | via | not read: no locator |
| Clamond, Didier. 'Efficient Resolution of the Colebrook Equation.' Industrial & Engineering Chemistry Research 48, no. 7 (April 1, 2009): 3665-71. doi:10.1021/ie801626g. http://math.unice.fr/%7Edidierc/DidPublis/ICR_2009.pdf | [spec/clamond.yaml](spec/clamond.yaml) | via | not read: no locator |
| Colebrook, C F.'Turbulent Flow in Pipes, with Particular Reference to the Transition Region Between the Smooth and Rough Pipe Laws.' Journal of the ICE 11, no. 4 (February 1, 1939): 133-156. doi:10.1680/ijoti.1939.13150. | [spec/colebrook.yaml](spec/colebrook.yaml) | via | not read: no locator |
| Crane Co. Flow of Fluids Through Valves, Fittings, and Pipe. Crane, 2009. | [spec/darcy_weisbach.yaml](spec/darcy_weisbach.yaml) | via | not read: no locator |
| Eck, B.: Technische Strömungslehre. Springer, New York (1973) | [spec/eck_1973.yaml](spec/eck_1973.yaml) | via | not read: no locator |
| Fang, Xiande, Yu Xu, and Zhanru Zhou. 'New Correlations of Single-Phase Friction Factor for Turbulent Pipe Flow and Evaluation of Existing Single-Phase Friction Factor Correlations.' Nuclear Engineering and Design, The International Conference on Structural Mechanics in Reactor Technology (SMiRT19) Special Section, 241, no. 3 (March 2011): 897-902. doi:10.1016/j.nucengdes.2010.12.019. | [spec/fang_2011.yaml](spec/fang_2011.yaml) | via | not read: no locator |
| Avila, Kerstin, David Moxey, Alberto de Lozar, Marc Avila, Dwight Barkley, and Björn Hof. 'The Onset of Turbulence in Pipe Flow.' Science 333, no. 6039 (July 8, 2011): 192-96. doi:10.1126/science.1203223. | [spec/friction_factor.yaml](spec/friction_factor.yaml) | via | not read: no locator |
| Haaland, S. E. 'Simple and Explicit Formulas for the Friction Factor in Turbulent Pipe Flow.' Journal of Fluids Engineering 105, no. 1 (March 1, 1983): 89-90. doi:10.1115/1.3240948. | [spec/haaland.yaml](spec/haaland.yaml) | via | not read: no locator |
| Jain, Akalank K. 'Accurate Explicit Equation for Friction Factor.' Journal of the Hydraulics Division 102, no. 5 (May 1976): 674-77. | [spec/jain_1976.yaml](spec/jain_1976.yaml) | via | not read: no locator |
| Cengel, Yunus, and John Cimbala. Fluid Mechanics: Fundamentals and Applications. Boston: McGraw Hill Higher Education, 2006. | [spec/laminar.yaml](spec/laminar.yaml) | via | not read: no locator |
| McKEON, B. J., C. J. SWANSON, M. V. ZAGAROLA, R. J. DONNELLY, and A. J. SMITS. 'Friction Factors for Smooth Pipe Flow.' Journal of Fluid Mechanics 511 (July 1, 2004): 41-44. doi:10.1017/S0022112004009796. | [spec/laminar.yaml](spec/laminar.yaml) | via | not read: no locator |
| Manadilli, G.: Replace implicit equations with signomial functions. Chem. Eng. 104, 129 (1997) | [spec/manadilli_1997.yaml](spec/manadilli_1997.yaml) | via | not read: no locator |
| Moody, L.F.: An approximate formula for pipe friction factors. Trans. Am. Soc. Mech. Eng. 69,1005-1006 (1947) | [spec/moody.yaml](spec/moody.yaml) | via | not read: no locator |
| Papaevangelou, G., Evangelides, C., Tzimopoulos, C.: A New Explicit Relation for the Friction Factor Coefficient in the Darcy-Weisbach Equation, pp. 166-172. Protection and Restoration of the Environment Corfu, Greece: University of Ioannina Greece and Stevens Institute of Technology New Jersey (2010) | [spec/papaevangelo_2010.yaml](spec/papaevangelo_2010.yaml) | via | not read: no locator |
| Rennels, Donald C., and Hobart M. Hudson. Pipe Flow: A Practical and Comprehensive Guide. 1st edition. Hoboken, N.J: Wiley, 2012. | [spec/prandtl_von_karman_nikuradse.yaml](spec/prandtl_von_karman_nikuradse.yaml) | via | not read: no locator |
| McGovern, Jim. 'Technical Note: Friction Factor Diagrams for Pipe Flow.' Paper, October 3, 2011. http://arrow.dit.ie/engschmecart/28. | [spec/prandtl_von_karman_nikuradse.yaml](spec/prandtl_von_karman_nikuradse.yaml) | via | not read: no locator |
| Rao, A.R., Kumar, B.: Friction factor for turbulent pipe flow. Division of Mechanical Sciences, Civil Engineering Indian Institute of Science Bangalore, India ID Code 9587 (2007) | [spec/rao_kumar_2007.yaml](spec/rao_kumar_2007.yaml) | via | not read: no locator |
| Romeo, Eva, Carlos Royo, and Antonio Monzon. 'Improved Explicit Equations for Estimation of the Friction Factor in Rough and Smooth Pipes.' Chemical Engineering Journal 86, no. 3 (April 28, 2002): 369-74. doi:10.1016/S1385-8947(01)00254-6. | [spec/romeo_2002.yaml](spec/romeo_2002.yaml) | via | not read: no locator |
| Round, G. F. 'An Explicit Approximation for the Friction Factor-Reynolds Number Relation for Rough and Smooth Pipes.' The Canadian Journal of Chemical Engineering 58, no. 1 (February 1, 1980): 122-23. doi:10.1002/cjce.5450580119. | [spec/round_1980.yaml](spec/round_1980.yaml) | via | not read: no locator |
| Serghides, T. K. (1984). 'Estimate friction factor accurately' Chemical Engineering, Vol. 91(5), pp. 63-64. | [spec/serghides_1.yaml](spec/serghides_1.yaml) | via | not read: no locator |
| Shacham, M. 'Comments on: 'An Explicit Equation for Friction Factor in Pipe.'' Industrial & Engineering Chemistry Fundamentals 19, no. 2 (May 1, 1980): 228-228. doi:10.1021/i160074a019. | [spec/shacham_1980.yaml](spec/shacham_1980.yaml) | via | not read: no locator |
| Goudar, Chetan T., and Jagadeesh R. Sonnad. 'Explicit Friction Factor Correlation for Turbulent Flow in Smooth Pipes.' Industrial & Engineering Chemistry Research 42, no. 12 (2003): 2878-80. https://doi.org/10.1021/ie0300676. | [spec/sonnad_goudar_2006.yaml](spec/sonnad_goudar_2006.yaml) | via | not read: no locator |
| Swamee, Prabhata K., and Akalank K. Jain. 'Explicit Equations for Pipe-Flow Problems.' Journal of the Hydraulics Division 102, no. 5 (May 1976): 657-664. | [spec/swamee_jain_1976.yaml](spec/swamee_jain_1976.yaml) | via | not read: no locator |
| Tsal, R.J.: Altshul-Tsal friction factor equation. Heat-Piping-Air Cond. 8, 30-45 (1989) | [spec/tsal_1989.yaml](spec/tsal_1989.yaml) | via | not read: no locator |
| Wood, D.J.: An Explicit Friction Factor Relationship, vol. 60. Civil Engineering American Society of Civil Engineers (1966) | [spec/wood_1966.yaml](spec/wood_1966.yaml) | via | not read: no locator |
| Zigrang, D. J., and N. D. Sylvester. 'Explicit Approximations to the Solution of Colebrook's Friction Factor Equation.' AIChE Journal 28, no. 3 (May 1, 1982): 514-15. doi:10.1002/aic.690280323. | [spec/zigrang_sylvester_1.yaml](spec/zigrang_sylvester_1.yaml) | via | not read: no locator |
| Fritsch, Shafer and Crowley (1973), for the Lambert W iteration | [spec/colebrook.yaml](spec/colebrook.yaml) | none | not read: no locator |
| Winitzki (2003), for the Lambert W start value | [spec/colebrook.yaml](spec/colebrook.yaml) | none | not read: no locator |

The duct functions derive no-slip Poisson solutions and area/perimeter identities in
`src/duct_laminar.rs`; no paper was read and no fitted constant is used. The independent
`tools/oracle/gen_duct_laminar.py` oracle uses mpmath under the licence listed above.
