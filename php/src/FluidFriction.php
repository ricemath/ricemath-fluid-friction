<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\FluidFriction;

/** Static methods that call the C library. The names are the C names in camel case. */
final class FluidFriction
{
    private function __construct()
    {
    }

    public static function colebrook(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_colebrook($re, $ed, $out));
        return $out[0];
    }

    public static function colebrookF32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_colebrook_f32($re, $ed, $out));
        return $out[0];
    }

    public static function clamond(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_clamond($re, $ed, $out));
        return $out[0];
    }

    public static function clamondF32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_clamond_f32($re, $ed, $out));
        return $out[0];
    }

    public static function moody(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_moody($re, $ed, $out));
        return $out[0];
    }

    public static function moodyF32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_moody_f32($re, $ed, $out));
        return $out[0];
    }

    public static function alshul1952(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_alshul_1952($re, $ed, $out));
        return $out[0];
    }

    public static function alshul1952F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_alshul_1952_f32($re, $ed, $out));
        return $out[0];
    }

    public static function wood1966(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_wood_1966($re, $ed, $out));
        return $out[0];
    }

    public static function wood1966F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_wood_1966_f32($re, $ed, $out));
        return $out[0];
    }

    public static function churchill1973(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_churchill_1973($re, $ed, $out));
        return $out[0];
    }

    public static function churchill1973F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_churchill_1973_f32($re, $ed, $out));
        return $out[0];
    }

    public static function eck1973(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_eck_1973($re, $ed, $out));
        return $out[0];
    }

    public static function eck1973F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_eck_1973_f32($re, $ed, $out));
        return $out[0];
    }

    public static function jain1976(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_jain_1976($re, $ed, $out));
        return $out[0];
    }

    public static function jain1976F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_jain_1976_f32($re, $ed, $out));
        return $out[0];
    }

    public static function swameeJain1976(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_swamee_jain_1976($re, $ed, $out));
        return $out[0];
    }

    public static function swameeJain1976F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_swamee_jain_1976_f32($re, $ed, $out));
        return $out[0];
    }

    public static function churchill1977(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_churchill_1977($re, $ed, $out));
        return $out[0];
    }

    public static function churchill1977F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_churchill_1977_f32($re, $ed, $out));
        return $out[0];
    }

    public static function chen1979(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_chen_1979($re, $ed, $out));
        return $out[0];
    }

    public static function chen1979F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_chen_1979_f32($re, $ed, $out));
        return $out[0];
    }

    public static function round1980(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_round_1980($re, $ed, $out));
        return $out[0];
    }

    public static function round1980F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_round_1980_f32($re, $ed, $out));
        return $out[0];
    }

    public static function shacham1980(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_shacham_1980($re, $ed, $out));
        return $out[0];
    }

    public static function shacham1980F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_shacham_1980_f32($re, $ed, $out));
        return $out[0];
    }

    public static function barr1981(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_barr_1981($re, $ed, $out));
        return $out[0];
    }

    public static function barr1981F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_barr_1981_f32($re, $ed, $out));
        return $out[0];
    }

    public static function zigrangSylvester1(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_zigrang_sylvester_1($re, $ed, $out));
        return $out[0];
    }

    public static function zigrangSylvester1F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_zigrang_sylvester_1_f32($re, $ed, $out));
        return $out[0];
    }

    public static function zigrangSylvester2(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_zigrang_sylvester_2($re, $ed, $out));
        return $out[0];
    }

    public static function zigrangSylvester2F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_zigrang_sylvester_2_f32($re, $ed, $out));
        return $out[0];
    }

    public static function haaland(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_haaland($re, $ed, $out));
        return $out[0];
    }

    public static function haalandF32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_haaland_f32($re, $ed, $out));
        return $out[0];
    }

    public static function serghides1(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_serghides_1($re, $ed, $out));
        return $out[0];
    }

    public static function serghides1F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_serghides_1_f32($re, $ed, $out));
        return $out[0];
    }

    public static function serghides2(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_serghides_2($re, $ed, $out));
        return $out[0];
    }

    public static function serghides2F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_serghides_2_f32($re, $ed, $out));
        return $out[0];
    }

    public static function tsal1989(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_tsal_1989($re, $ed, $out));
        return $out[0];
    }

    public static function tsal1989F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_tsal_1989_f32($re, $ed, $out));
        return $out[0];
    }

    public static function manadilli1997(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_manadilli_1997($re, $ed, $out));
        return $out[0];
    }

    public static function manadilli1997F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_manadilli_1997_f32($re, $ed, $out));
        return $out[0];
    }

    public static function romeo2002(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_romeo_2002($re, $ed, $out));
        return $out[0];
    }

    public static function romeo2002F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_romeo_2002_f32($re, $ed, $out));
        return $out[0];
    }

    public static function sonnadGoudar2006(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_sonnad_goudar_2006($re, $ed, $out));
        return $out[0];
    }

    public static function sonnadGoudar2006F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_sonnad_goudar_2006_f32($re, $ed, $out));
        return $out[0];
    }

    public static function raoKumar2007(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_rao_kumar_2007($re, $ed, $out));
        return $out[0];
    }

    public static function raoKumar2007F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_rao_kumar_2007_f32($re, $ed, $out));
        return $out[0];
    }

    public static function buzzelli2008(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_buzzelli_2008($re, $ed, $out));
        return $out[0];
    }

    public static function buzzelli2008F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_buzzelli_2008_f32($re, $ed, $out));
        return $out[0];
    }

    public static function avciKaragoz2009(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_avci_karagoz_2009($re, $ed, $out));
        return $out[0];
    }

    public static function avciKaragoz2009F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_avci_karagoz_2009_f32($re, $ed, $out));
        return $out[0];
    }

    public static function papaevangelo2010(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_papaevangelo_2010($re, $ed, $out));
        return $out[0];
    }

    public static function papaevangelo2010F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_papaevangelo_2010_f32($re, $ed, $out));
        return $out[0];
    }

    public static function brkic2011_1(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_brkic_2011_1($re, $ed, $out));
        return $out[0];
    }

    public static function brkic2011_1F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_brkic_2011_1_f32($re, $ed, $out));
        return $out[0];
    }

    public static function brkic2011_2(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_brkic_2011_2($re, $ed, $out));
        return $out[0];
    }

    public static function brkic2011_2F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_brkic_2011_2_f32($re, $ed, $out));
        return $out[0];
    }

    public static function fang2011(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_fang_2011($re, $ed, $out));
        return $out[0];
    }

    public static function fang2011F32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_fang_2011_f32($re, $ed, $out));
        return $out[0];
    }

    public static function laminar(float $re): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_laminar($re, $out));
        return $out[0];
    }

    public static function laminarF32(float $re): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_laminar_f32($re, $out));
        return $out[0];
    }

    public static function blasius(float $re): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_blasius($re, $out));
        return $out[0];
    }

    public static function blasiusF32(float $re): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_blasius_f32($re, $out));
        return $out[0];
    }

    public static function prandtlVonKarmanNikuradse(float $re): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_prandtl_von_karman_nikuradse($re, $out));
        return $out[0];
    }

    public static function prandtlVonKarmanNikuradseF32(float $re): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_prandtl_von_karman_nikuradse_f32($re, $out));
        return $out[0];
    }

    public static function vonKarman(float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_von_karman($ed, $out));
        return $out[0];
    }

    public static function vonKarmanF32(float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_von_karman_f32($ed, $out));
        return $out[0];
    }

    public static function frictionFactor(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_friction_factor($re, $ed, $out));
        return $out[0];
    }

    public static function frictionFactorF32(float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_friction_factor_f32($re, $ed, $out));
        return $out[0];
    }

    public static function frictionFactorWith(Method|int $method, float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_friction_factor_with(Method::code($method), $re, $ed, $out));
        return $out[0];
    }

    public static function frictionFactorWithF32(Method|int $method, float $re, float $ed): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_friction_factor_with_f32(Method::code($method), $re, $ed, $out));
        return $out[0];
    }

    public static function darcyWeisbach(
        float $fd,
        float $l,
        float $d,
        float $rho,
        float $v,
    ): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_darcy_weisbach($fd, $l, $d, $rho, $v, $out));
        return $out[0];
    }

    public static function darcyWeisbachF32(
        float $fd,
        float $l,
        float $d,
        float $rho,
        float $v,
    ): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_darcy_weisbach_f32($fd, $l, $d, $rho, $v, $out));
        return $out[0];
    }

    public static function onePhaseDp(
        float $m,
        float $rho,
        float $mu,
        float $d,
        float $roughness,
        float $l,
    ): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_one_phase_dp($m, $rho, $mu, $d, $roughness, $l, $out));
        return $out[0];
    }

    public static function onePhaseDpF32(
        float $m,
        float $rho,
        float $mu,
        float $d,
        float $roughness,
        float $l,
    ): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_one_phase_dp_f32($m, $rho, $mu, $d, $roughness, $l, $out));
        return $out[0];
    }

    public static function pipePressureDrop(
        float $volumeFlow,
        float $density,
        float $viscosity,
        float $diameter,
        float $roughness,
        float $length,
        float $gravity,
    ): PipePressureDrop
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_pipe_pressure_drop[1]');
        Library::check($ffi, $ffi->rm_friction_pipe_pressure_drop($volumeFlow, $density, $viscosity, $diameter, $roughness, $length, $gravity, $out));
        return PipePressureDrop::fromRecord($out[0]);
    }

    public static function pipePressureDropF32(
        float $volumeFlow,
        float $density,
        float $viscosity,
        float $diameter,
        float $roughness,
        float $length,
        float $gravity,
    ): PipePressureDrop
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_pipe_pressure_drop_f32[1]');
        Library::check($ffi, $ffi->rm_friction_pipe_pressure_drop_f32($volumeFlow, $density, $viscosity, $diameter, $roughness, $length, $gravity, $out));
        return PipePressureDrop::fromRecord($out[0]);
    }

    public static function rectangularLaminarProduct(float $aspectRatio): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_rectangular_laminar_product($aspectRatio, $out));
        return $out[0];
    }

    public static function rectangularLaminarProductF32(float $aspectRatio): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_rectangular_laminar_product_f32($aspectRatio, $out));
        return $out[0];
    }

    public static function annularLaminarProduct(float $radiusRatio): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_annular_laminar_product($radiusRatio, $out));
        return $out[0];
    }

    public static function annularLaminarProductF32(float $radiusRatio): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_annular_laminar_product_f32($radiusRatio, $out));
        return $out[0];
    }

    public static function rectangularHydraulicDiameter(float $width, float $height): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_rectangular_hydraulic_diameter($width, $height, $out));
        return $out[0];
    }

    public static function rectangularHydraulicDiameterF32(float $width, float $height): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_rectangular_hydraulic_diameter_f32($width, $height, $out));
        return $out[0];
    }

    public static function annularHydraulicDiameter(float $innerRadius, float $outerRadius): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        Library::check($ffi, $ffi->rm_friction_annular_hydraulic_diameter($innerRadius, $outerRadius, $out));
        return $out[0];
    }

    public static function annularHydraulicDiameterF32(
        float $innerRadius,
        float $outerRadius,
    ): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('float[1]');
        Library::check($ffi, $ffi->rm_friction_annular_hydraulic_diameter_f32($innerRadius, $outerRadius, $out));
        return $out[0];
    }

    public static function statusKind(int $status): int
    {
        return Library::ffi()->rm_friction_status_kind($status);
    }

    public static function statusInput(int $status): int
    {
        return Library::ffi()->rm_friction_status_input($status);
    }

    public static function statusName(int $status): string
    {
        return Library::text(Library::ffi()->rm_friction_status_name($status));
    }

    public static function version(): string
    {
        return Library::text(Library::ffi()->rm_friction_version());
    }

    public static function methodCount(): int
    {
        return Library::ffi()->rm_friction_method_count();
    }

    public static function methodName(Method|int $method): string
    {
        return Library::text(Library::ffi()->rm_friction_method_name(Method::code($method)));
    }

    public static function laminarTransitionPipe(): float
    {
        return Library::ffi()->rm_friction_laminar_transition_pipe();
    }

    public static function noteText(int $note): string
    {
        return Library::text(Library::ffi()->rm_friction_note_text($note));
    }

    public static function colebrookPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_colebrook_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function colebrookPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_colebrook_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function clamondPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_clamond_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function clamondPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_clamond_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function moodyPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_moody_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function moodyPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_moody_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function alshul1952Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_alshul_1952_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function alshul1952PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_alshul_1952_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function wood1966Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_wood_1966_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function wood1966PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_wood_1966_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function churchill1973Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_churchill_1973_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function churchill1973PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_churchill_1973_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function eck1973Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_eck_1973_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function eck1973PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_eck_1973_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function jain1976Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_jain_1976_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function jain1976PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_jain_1976_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function swameeJain1976Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_swamee_jain_1976_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function swameeJain1976PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_swamee_jain_1976_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function churchill1977Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_churchill_1977_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function churchill1977PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_churchill_1977_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function chen1979Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_chen_1979_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function chen1979PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_chen_1979_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function round1980Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_round_1980_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function round1980PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_round_1980_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function shacham1980Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_shacham_1980_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function shacham1980PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_shacham_1980_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function barr1981Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_barr_1981_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function barr1981PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_barr_1981_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function zigrangSylvester1Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_zigrang_sylvester_1_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function zigrangSylvester1PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_zigrang_sylvester_1_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function zigrangSylvester2Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_zigrang_sylvester_2_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function zigrangSylvester2PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_zigrang_sylvester_2_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function haalandPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_haaland_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function haalandPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_haaland_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function serghides1Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_serghides_1_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function serghides1PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_serghides_1_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function serghides2Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_serghides_2_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function serghides2PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_serghides_2_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function tsal1989Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_tsal_1989_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function tsal1989PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_tsal_1989_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function manadilli1997Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_manadilli_1997_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function manadilli1997PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_manadilli_1997_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function romeo2002Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_romeo_2002_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function romeo2002PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_romeo_2002_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function sonnadGoudar2006Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_sonnad_goudar_2006_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function sonnadGoudar2006PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_sonnad_goudar_2006_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function raoKumar2007Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_rao_kumar_2007_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function raoKumar2007PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_rao_kumar_2007_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function buzzelli2008Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_buzzelli_2008_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function buzzelli2008PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_buzzelli_2008_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function avciKaragoz2009Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_avci_karagoz_2009_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function avciKaragoz2009PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_avci_karagoz_2009_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function papaevangelo2010Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_papaevangelo_2010_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function papaevangelo2010PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_papaevangelo_2010_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function brkic2011_1Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_brkic_2011_1_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function brkic2011_1PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_brkic_2011_1_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function brkic2011_2Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_brkic_2011_2_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function brkic2011_2PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_brkic_2011_2_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function fang2011Propagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_fang_2011_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function fang2011PropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_fang_2011_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function frictionFactorPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_friction_factor_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function frictionFactorPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_friction_factor_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function laminarPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 1, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_laminar_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function laminarPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_laminar_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function blasiusPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 1, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_blasius_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function blasiusPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_blasius_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function prandtlVonKarmanNikuradsePropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 1, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_prandtl_von_karman_nikuradse_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function prandtlVonKarmanNikuradsePropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_prandtl_von_karman_nikuradse_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function vonKarmanPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 1, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_von_karman_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function vonKarmanPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_von_karman_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function darcyWeisbachPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 5, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_darcy_weisbach_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function darcyWeisbachPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_darcy_weisbach_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function onePhaseDpPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 6, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_one_phase_dp_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function onePhaseDpPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_one_phase_dp_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function rectangularLaminarProductPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 1, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_rectangular_laminar_product_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function rectangularLaminarProductPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_rectangular_laminar_product_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function annularLaminarProductPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 1, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_annular_laminar_product_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function annularLaminarProductPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_annular_laminar_product_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function rectangularHydraulicDiameterPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_rectangular_hydraulic_diameter_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function rectangularHydraulicDiameterPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_rectangular_hydraulic_diameter_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function annularHydraulicDiameterPropagate(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_annular_hydraulic_diameter_propagate($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function annularHydraulicDiameterPropagateF32(
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_annular_hydraulic_diameter_propagate_f32($b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function frictionFactorWithPropagate(
        Method|int $method,
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'double', 2, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_friction_factor_with_propagate(Method::code($method), $b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function frictionFactorWithPropagateF32(
        Method|int $method,
        array $x,
        array $stdDev,
        ?array $correlation = null,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $b = Library::buffers($ffi, 'float', 0, $x, $stdDev, $correlation);
        $status = $ffi->rm_friction_friction_factor_with_propagate_f32(Method::code($method), $b['x'], $b['sd'], $b['corr'],
            $b['value'], $b['sdOut'], $b['note'], $b['grad'], $b['detail']);
        return Library::propagateResult($ffi, $b, $status);
    }

    public static function colebrookU(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_colebrook_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function colebrookF32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_colebrook_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function clamondU(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_clamond_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function clamondF32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_clamond_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function moodyU(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_moody_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function moodyF32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_moody_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function alshul1952U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_alshul_1952_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function alshul1952F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_alshul_1952_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function wood1966U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_wood_1966_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function wood1966F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_wood_1966_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function churchill1973U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_churchill_1973_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function churchill1973F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_churchill_1973_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function eck1973U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_eck_1973_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function eck1973F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_eck_1973_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function jain1976U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_jain_1976_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function jain1976F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_jain_1976_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function swameeJain1976U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_swamee_jain_1976_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function swameeJain1976F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_swamee_jain_1976_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function churchill1977U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_churchill_1977_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function churchill1977F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_churchill_1977_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function chen1979U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_chen_1979_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function chen1979F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_chen_1979_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function round1980U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_round_1980_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function round1980F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_round_1980_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function shacham1980U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_shacham_1980_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function shacham1980F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_shacham_1980_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function barr1981U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_barr_1981_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function barr1981F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_barr_1981_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function zigrangSylvester1U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_zigrang_sylvester_1_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function zigrangSylvester1F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_zigrang_sylvester_1_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function zigrangSylvester2U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_zigrang_sylvester_2_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function zigrangSylvester2F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_zigrang_sylvester_2_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function haalandU(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_haaland_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function haalandF32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_haaland_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function serghides1U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_serghides_1_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function serghides1F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_serghides_1_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function serghides2U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_serghides_2_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function serghides2F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_serghides_2_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function tsal1989U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_tsal_1989_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function tsal1989F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_tsal_1989_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function manadilli1997U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_manadilli_1997_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function manadilli1997F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_manadilli_1997_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function romeo2002U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_romeo_2002_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function romeo2002F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_romeo_2002_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function sonnadGoudar2006U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_sonnad_goudar_2006_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function sonnadGoudar2006F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_sonnad_goudar_2006_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function raoKumar2007U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_rao_kumar_2007_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function raoKumar2007F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_rao_kumar_2007_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function buzzelli2008U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_buzzelli_2008_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function buzzelli2008F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_buzzelli_2008_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function avciKaragoz2009U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_avci_karagoz_2009_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function avciKaragoz2009F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_avci_karagoz_2009_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function papaevangelo2010U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_papaevangelo_2010_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function papaevangelo2010F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_papaevangelo_2010_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function brkic2011_1U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_brkic_2011_1_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function brkic2011_1F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_brkic_2011_1_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function brkic2011_2U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_brkic_2011_2_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function brkic2011_2F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_brkic_2011_2_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function fang2011U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_fang_2011_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function fang2011F32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_fang_2011_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function frictionFactorU(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_friction_factor_u(Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function frictionFactorF32U(Measured $re, Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_friction_factor_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function laminarU(Measured $re): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_laminar_u(Library::measured($ffi, 'rm_measured', $re), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function laminarF32U(Measured $re): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_laminar_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function blasiusU(Measured $re): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_blasius_u(Library::measured($ffi, 'rm_measured', $re), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function blasiusF32U(Measured $re): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_blasius_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function prandtlVonKarmanNikuradseU(Measured $re): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_prandtl_von_karman_nikuradse_u(Library::measured($ffi, 'rm_measured', $re), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function prandtlVonKarmanNikuradseF32U(Measured $re): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_prandtl_von_karman_nikuradse_f32_u(Library::measured($ffi, 'rm_measured_f32', $re), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function vonKarmanU(Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_von_karman_u(Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function vonKarmanF32U(Measured $ed): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_von_karman_f32_u(Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function darcyWeisbachU(
        Measured $fd,
        Measured $l,
        Measured $d,
        Measured $rho,
        Measured $v,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_darcy_weisbach_u(Library::measured($ffi, 'rm_measured', $fd), Library::measured($ffi, 'rm_measured', $l), Library::measured($ffi, 'rm_measured', $d), Library::measured($ffi, 'rm_measured', $rho), Library::measured($ffi, 'rm_measured', $v), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function darcyWeisbachF32U(
        Measured $fd,
        Measured $l,
        Measured $d,
        Measured $rho,
        Measured $v,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_darcy_weisbach_f32_u(Library::measured($ffi, 'rm_measured_f32', $fd), Library::measured($ffi, 'rm_measured_f32', $l), Library::measured($ffi, 'rm_measured_f32', $d), Library::measured($ffi, 'rm_measured_f32', $rho), Library::measured($ffi, 'rm_measured_f32', $v), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function onePhaseDpU(
        Measured $m,
        Measured $rho,
        Measured $mu,
        Measured $d,
        Measured $roughness,
        Measured $l,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_one_phase_dp_u(Library::measured($ffi, 'rm_measured', $m), Library::measured($ffi, 'rm_measured', $rho), Library::measured($ffi, 'rm_measured', $mu), Library::measured($ffi, 'rm_measured', $d), Library::measured($ffi, 'rm_measured', $roughness), Library::measured($ffi, 'rm_measured', $l), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function onePhaseDpF32U(
        Measured $m,
        Measured $rho,
        Measured $mu,
        Measured $d,
        Measured $roughness,
        Measured $l,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_one_phase_dp_f32_u(Library::measured($ffi, 'rm_measured_f32', $m), Library::measured($ffi, 'rm_measured_f32', $rho), Library::measured($ffi, 'rm_measured_f32', $mu), Library::measured($ffi, 'rm_measured_f32', $d), Library::measured($ffi, 'rm_measured_f32', $roughness), Library::measured($ffi, 'rm_measured_f32', $l), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function rectangularLaminarProductU(Measured $aspectRatio): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_rectangular_laminar_product_u(Library::measured($ffi, 'rm_measured', $aspectRatio), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function rectangularLaminarProductF32U(Measured $aspectRatio): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_rectangular_laminar_product_f32_u(Library::measured($ffi, 'rm_measured_f32', $aspectRatio), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function annularLaminarProductU(Measured $radiusRatio): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_annular_laminar_product_u(Library::measured($ffi, 'rm_measured', $radiusRatio), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function annularLaminarProductF32U(Measured $radiusRatio): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_annular_laminar_product_f32_u(Library::measured($ffi, 'rm_measured_f32', $radiusRatio), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function rectangularHydraulicDiameterU(
        Measured $width,
        Measured $height,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_rectangular_hydraulic_diameter_u(Library::measured($ffi, 'rm_measured', $width), Library::measured($ffi, 'rm_measured', $height), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function rectangularHydraulicDiameterF32U(
        Measured $width,
        Measured $height,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_rectangular_hydraulic_diameter_f32_u(Library::measured($ffi, 'rm_measured_f32', $width), Library::measured($ffi, 'rm_measured_f32', $height), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function annularHydraulicDiameterU(
        Measured $innerRadius,
        Measured $outerRadius,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_annular_hydraulic_diameter_u(Library::measured($ffi, 'rm_measured', $innerRadius), Library::measured($ffi, 'rm_measured', $outerRadius), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function annularHydraulicDiameterF32U(
        Measured $innerRadius,
        Measured $outerRadius,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_annular_hydraulic_diameter_f32_u(Library::measured($ffi, 'rm_measured_f32', $innerRadius), Library::measured($ffi, 'rm_measured_f32', $outerRadius), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function frictionFactorWithU(
        Method|int $method,
        Measured $re,
        Measured $ed,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_friction_factor_with_u(Method::code($method), Library::measured($ffi, 'rm_measured', $re), Library::measured($ffi, 'rm_measured', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }

    public static function frictionFactorWithF32U(
        Method|int $method,
        Measured $re,
        Measured $ed,
    ): UncertainResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('char*[1]');
        $status = $ffi->rm_friction_friction_factor_with_f32_u(Method::code($method), Library::measured($ffi, 'rm_measured_f32', $re), Library::measured($ffi, 'rm_measured_f32', $ed), $out, $detail);
        Library::check($ffi, $status, Library::detail($detail));
        return Library::measuredResult($out[0]);
    }
}
