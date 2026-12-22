package com.ricemath.fluidfriction;

/** A friction factor method that {@link FluidFriction#frictionFactorWith} accepts. */
public enum Method {
    /** The method laminar. */
    LAMINAR(0),
    /** The method colebrook. */
    COLEBROOK(1),
    /** The method clamond. */
    CLAMOND(2),
    /** The method blasius. */
    BLASIUS(3),
    /** The method prandtl_von_karman_nikuradse. */
    PRANDTL_VON_KARMAN_NIKURADSE(4),
    /** The method von_karman. */
    VON_KARMAN(5),
    /** The method moody. */
    MOODY(6),
    /** The method alshul_1952. */
    ALSHUL_1952(7),
    /** The method wood_1966. */
    WOOD_1966(8),
    /** The method churchill_1973. */
    CHURCHILL_1973(9),
    /** The method eck_1973. */
    ECK_1973(10),
    /** The method jain_1976. */
    JAIN_1976(11),
    /** The method swamee_jain_1976. */
    SWAMEE_JAIN_1976(12),
    /** The method churchill_1977. */
    CHURCHILL_1977(13),
    /** The method chen_1979. */
    CHEN_1979(14),
    /** The method round_1980. */
    ROUND_1980(15),
    /** The method shacham_1980. */
    SHACHAM_1980(16),
    /** The method barr_1981. */
    BARR_1981(17),
    /** The method zigrang_sylvester_1. */
    ZIGRANG_SYLVESTER_1(18),
    /** The method zigrang_sylvester_2. */
    ZIGRANG_SYLVESTER_2(19),
    /** The method haaland. */
    HAALAND(20),
    /** The method serghides_1. */
    SERGHIDES_1(21),
    /** The method serghides_2. */
    SERGHIDES_2(22),
    /** The method tsal_1989. */
    TSAL_1989(23),
    /** The method manadilli_1997. */
    MANADILLI_1997(24),
    /** The method romeo_2002. */
    ROMEO_2002(25),
    /** The method sonnad_goudar_2006. */
    SONNAD_GOUDAR_2006(26),
    /** The method rao_kumar_2007. */
    RAO_KUMAR_2007(27),
    /** The method buzzelli_2008. */
    BUZZELLI_2008(28),
    /** The method avci_karagoz_2009. */
    AVCI_KARAGOZ_2009(29),
    /** The method papaevangelo_2010. */
    PAPAEVANGELO_2010(30),
    /** The method brkic_2011_1. */
    BRKIC_2011_1(31),
    /** The method brkic_2011_2. */
    BRKIC_2011_2(32),
    /** The method fang_2011. */
    FANG_2011(33);

    private final int code;

    Method(int code) {
        this.code = code;
    }

    /**
     * Returns the code of this method in the C library.
     *
     * @return the method code
     */
    int code() {
        return code;
    }
}
