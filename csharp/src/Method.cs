namespace RiceMath.FluidFriction;

/// <summary>A friction factor method that <see cref="FluidFriction.FrictionFactorWith(Method, double, double)"/> accepts.</summary>
public enum Method
{
    /// <summary>The method laminar.</summary>
    Laminar = 0,
    /// <summary>The method colebrook.</summary>
    Colebrook = 1,
    /// <summary>The method clamond.</summary>
    Clamond = 2,
    /// <summary>The method blasius.</summary>
    Blasius = 3,
    /// <summary>The method prandtl_von_karman_nikuradse.</summary>
    PrandtlVonKarmanNikuradse = 4,
    /// <summary>The method von_karman.</summary>
    VonKarman = 5,
    /// <summary>The method moody.</summary>
    Moody = 6,
    /// <summary>The method alshul_1952.</summary>
    Alshul1952 = 7,
    /// <summary>The method wood_1966.</summary>
    Wood1966 = 8,
    /// <summary>The method churchill_1973.</summary>
    Churchill1973 = 9,
    /// <summary>The method eck_1973.</summary>
    Eck1973 = 10,
    /// <summary>The method jain_1976.</summary>
    Jain1976 = 11,
    /// <summary>The method swamee_jain_1976.</summary>
    SwameeJain1976 = 12,
    /// <summary>The method churchill_1977.</summary>
    Churchill1977 = 13,
    /// <summary>The method chen_1979.</summary>
    Chen1979 = 14,
    /// <summary>The method round_1980.</summary>
    Round1980 = 15,
    /// <summary>The method shacham_1980.</summary>
    Shacham1980 = 16,
    /// <summary>The method barr_1981.</summary>
    Barr1981 = 17,
    /// <summary>The method zigrang_sylvester_1.</summary>
    ZigrangSylvester1 = 18,
    /// <summary>The method zigrang_sylvester_2.</summary>
    ZigrangSylvester2 = 19,
    /// <summary>The method haaland.</summary>
    Haaland = 20,
    /// <summary>The method serghides_1.</summary>
    Serghides1 = 21,
    /// <summary>The method serghides_2.</summary>
    Serghides2 = 22,
    /// <summary>The method tsal_1989.</summary>
    Tsal1989 = 23,
    /// <summary>The method manadilli_1997.</summary>
    Manadilli1997 = 24,
    /// <summary>The method romeo_2002.</summary>
    Romeo2002 = 25,
    /// <summary>The method sonnad_goudar_2006.</summary>
    SonnadGoudar2006 = 26,
    /// <summary>The method rao_kumar_2007.</summary>
    RaoKumar2007 = 27,
    /// <summary>The method buzzelli_2008.</summary>
    Buzzelli2008 = 28,
    /// <summary>The method avci_karagoz_2009.</summary>
    AvciKaragoz2009 = 29,
    /// <summary>The method papaevangelo_2010.</summary>
    Papaevangelo2010 = 30,
    /// <summary>The method brkic_2011_1.</summary>
    Brkic2011_1 = 31,
    /// <summary>The method brkic_2011_2.</summary>
    Brkic2011_2 = 32,
    /// <summary>The method fang_2011.</summary>
    Fang2011 = 33,
}
