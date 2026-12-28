<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\FluidFriction;

/** The correlation methods of the library. */
enum Method: int
{
    case Laminar = 0;
    case Colebrook = 1;
    case Clamond = 2;
    case Blasius = 3;
    case PrandtlVonKarmanNikuradse = 4;
    case VonKarman = 5;
    case Moody = 6;
    case Alshul1952 = 7;
    case Wood1966 = 8;
    case Churchill1973 = 9;
    case Eck1973 = 10;
    case Jain1976 = 11;
    case SwameeJain1976 = 12;
    case Churchill1977 = 13;
    case Chen1979 = 14;
    case Round1980 = 15;
    case Shacham1980 = 16;
    case Barr1981 = 17;
    case ZigrangSylvester1 = 18;
    case ZigrangSylvester2 = 19;
    case Haaland = 20;
    case Serghides1 = 21;
    case Serghides2 = 22;
    case Tsal1989 = 23;
    case Manadilli1997 = 24;
    case Romeo2002 = 25;
    case SonnadGoudar2006 = 26;
    case RaoKumar2007 = 27;
    case Buzzelli2008 = 28;
    case AvciKaragoz2009 = 29;
    case Papaevangelo2010 = 30;
    case Brkic20111 = 31;
    case Brkic20112 = 32;
    case Fang2011 = 33;

    /** Return the C code of a method or of an integer. */
    public static function code(self|int $method): int
    {
        return $method instanceof self ? $method->value : $method;
    }
}
