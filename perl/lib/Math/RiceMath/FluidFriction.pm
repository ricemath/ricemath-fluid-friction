package Math::RiceMath::FluidFriction;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::FluidFriction::FFI;

our $VERSION = 'v0.1.1';

# Row: name, C name, argument names; makes the function and its _f32 twin.
my @TABLE = (
    [ colebrook                    => 'colebrook',                    [qw(re ed)] ],
    [ moody                        => 'moody',                        [qw(re ed)] ],
    [ alshul_1952                  => 'alshul_1952',                  [qw(re ed)] ],
    [ wood_1966                    => 'wood_1966',                    [qw(re ed)] ],
    [ churchill_1973               => 'churchill_1973',               [qw(re ed)] ],
    [ eck_1973                     => 'eck_1973',                     [qw(re ed)] ],
    [ jain_1976                    => 'jain_1976',                    [qw(re ed)] ],
    [ swamee_jain_1976             => 'swamee_jain_1976',             [qw(re ed)] ],
    [ churchill_1977               => 'churchill_1977',               [qw(re ed)] ],
    [ chen_1979                    => 'chen_1979',                    [qw(re ed)] ],
    [ round_1980                   => 'round_1980',                   [qw(re ed)] ],
    [ shacham_1980                 => 'shacham_1980',                 [qw(re ed)] ],
    [ barr_1981                    => 'barr_1981',                    [qw(re ed)] ],
    [ zigrang_sylvester_1          => 'zigrang_sylvester_1',          [qw(re ed)] ],
    [ zigrang_sylvester_2          => 'zigrang_sylvester_2',          [qw(re ed)] ],
    [ haaland                      => 'haaland',                      [qw(re ed)] ],
    [ serghides_1                  => 'serghides_1',                  [qw(re ed)] ],
    [ serghides_2                  => 'serghides_2',                  [qw(re ed)] ],
    [ tsal_1989                    => 'tsal_1989',                    [qw(re ed)] ],
    [ manadilli_1997               => 'manadilli_1997',               [qw(re ed)] ],
    [ romeo_2002                   => 'romeo_2002',                   [qw(re ed)] ],
    [ sonnad_goudar_2006           => 'sonnad_goudar_2006',           [qw(re ed)] ],
    [ rao_kumar_2007               => 'rao_kumar_2007',               [qw(re ed)] ],
    [ buzzelli_2008                => 'buzzelli_2008',                [qw(re ed)] ],
    [ avci_karagoz_2009            => 'avci_karagoz_2009',            [qw(re ed)] ],
    [ papaevangelo_2010            => 'papaevangelo_2010',            [qw(re ed)] ],
    [ brkic_2011_1                 => 'brkic_2011_1',                 [qw(re ed)] ],
    [ brkic_2011_2                 => 'brkic_2011_2',                 [qw(re ed)] ],
    [ fang_2011                    => 'fang_2011',                    [qw(re ed)] ],
    [ laminar                      => 'laminar',                      [qw(re)] ],
    [ clamond                      => 'clamond',                      [qw(re ed)] ],
    [ blasius                      => 'blasius',                      [qw(re)] ],
    [ prandtl_von_karman_nikuradse => 'prandtl_von_karman_nikuradse', [qw(re)] ],
    [ von_karman                   => 'von_karman',                   [qw(ed)] ],
    [ friction_factor              => 'friction_factor',              [qw(re ed)] ],
    [ friction_factor_with         => 'friction_factor_with',         [qw(method re ed)] ],
    [ darcy_weisbach               => 'darcy_weisbach',               [qw(fd l d rho v)] ],
    [ one_phase_dp                 => 'one_phase_dp', [qw(m rho mu d roughness l)] ],
);

our @EXPORT_OK   = map { ( $_->[0], "$_->[0]_f32" ) } @TABLE;
our %EXPORT_TAGS = ( all => [@EXPORT_OK] );

# The C function is bound at the first call, so loading the module needs no library.
sub _make_function {
    my ( $name, $c_name, $args, $type, $suffix ) = @_;
    my $count = scalar @{$args};
    my $bound;
    return sub {
        if ( @_ != $count ) {
            croak "$name$suffix expects $count arguments (@{$args})";
        }
        $bound //= Math::RiceMath::FluidFriction::FFI::value_function( "$c_name$suffix", $args,
            $type );
        my $out    = 0;
        my $status = $bound->call( @_, \$out );
        if ( $status != 0 ) {
            Math::RiceMath::FluidFriction::FFI::throw_status($status);
        }
        return $out;
    };
}

for my $row (@TABLE) {
    my ( $name, $c_name, $args ) = @{$row};
    for my $variant ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$variant};
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subs are made from the table
        no strict 'refs';
        *{ __PACKAGE__ . "::$name$suffix" }
            = _make_function( $name, $c_name, $args, $type, $suffix );
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidFriction - Darcy friction factor correlations over the C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidFriction qw(colebrook haaland_f32);
    my $f = colebrook( 1e5, 1e-4 );

=head1 DESCRIPTION

This module binds the C library of the ricemath-fluid-friction crate with
L<FFI::Platypus>. Friction functions return the Darcy friction factor; pressure functions return
pressure drop in Pa. Inputs follow the Rust and C argument order. Each function
has an C<_f32> twin that works in single precision. The C library is a build
product: set C<RICEMATH_FLUID_FRICTION_LIB> to its path, or build it with
C<cargo build --release -p ricemath-fluid-friction-capi>.

=head1 FUNCTIONS

The following functions take C<re> and C<ed>. Each has an C<_f32> twin. The functions
are C<colebrook>, C<moody>, C<alshul_1952>, C<wood_1966>, C<churchill_1973>,
C<eck_1973>, C<jain_1976>, C<swamee_jain_1976>, C<churchill_1977>,
C<chen_1979>, C<round_1980>, C<shacham_1980>, C<barr_1981>,
C<zigrang_sylvester_1>, C<zigrang_sylvester_2>, C<haaland>, C<serghides_1>,
C<serghides_2>, C<tsal_1989>, C<manadilli_1997> and C<romeo_2002>. The twins
are C<colebrook_f32>, C<moody_f32>, C<alshul_1952_f32>, C<wood_1966_f32>,
C<churchill_1973_f32>, C<eck_1973_f32>, C<jain_1976_f32>,
C<swamee_jain_1976_f32>, C<churchill_1977_f32>, C<chen_1979_f32>,
C<round_1980_f32>, C<shacham_1980_f32>, C<barr_1981_f32>,
C<zigrang_sylvester_1_f32>, C<zigrang_sylvester_2_f32>, C<haaland_f32>,
C<serghides_1_f32>, C<serghides_2_f32>, C<tsal_1989_f32>,
C<manadilli_1997_f32> and C<romeo_2002_f32>.

Two-input additions take C<re> and C<ed>: C<sonnad_goudar_2006>, C<rao_kumar_2007>,
C<buzzelli_2008>, C<avci_karagoz_2009>, C<papaevangelo_2010>, C<brkic_2011_1>,
C<brkic_2011_2>, C<fang_2011>, C<clamond>, C<friction_factor>.

Their single-precision twins are C<sonnad_goudar_2006_f32>, C<rao_kumar_2007_f32>,
C<buzzelli_2008_f32>, C<avci_karagoz_2009_f32>, C<papaevangelo_2010_f32>,
C<brkic_2011_1_f32>, C<brkic_2011_2_f32>, C<fang_2011_f32>, C<clamond_f32>,
C<friction_factor_f32>.

=head2 laminar(re)

C<laminar> and C<laminar_f32> take C<re>.

=head2 blasius(re)

C<blasius> and C<blasius_f32> take C<re>.

=head2 prandtl_von_karman_nikuradse(re)

C<prandtl_von_karman_nikuradse> and C<prandtl_von_karman_nikuradse_f32> take C<re>.

=head2 von_karman(ed)

C<von_karman> and C<von_karman_f32> take C<ed>.

=head2 friction_factor_with(method, re, ed)

C<friction_factor_with> and C<friction_factor_with_f32> take C<method>, C<re>, C<ed>.

=head2 darcy_weisbach(fd, l, d, rho, v)

C<darcy_weisbach> and C<darcy_weisbach_f32> take C<fd>, C<l>, C<d>, C<rho>, C<v>.

=head2 one_phase_dp(m, rho, mu, d, roughness, l)

C<one_phase_dp> and C<one_phase_dp_f32> take C<m>, C<rho>, C<mu>, C<d>, C<roughness>, C<l>.

C<re> is Reynolds number and C<ed> is relative roughness. C<laminar>
returns C<64 / re>. The limit functions evaluate their named pipe limits.
C<friction_factor> selects laminar below C<re = 2040>, else Clamond.
C<friction_factor_with> takes a C method number (0 through 33); it also
selects laminar below 2040. For example, 1 selects Colebrook, 2 Clamond,
and 33 Fang. The method argument remains an integer for the C<_f32> twin.

Pressure inputs use SI units: C<fd> is Darcy factor, C<l> and C<d> are
length and diameter in m, C<rho> density in kg/m^3, C<v> velocity in m/s,
C<m> mass flow in kg/s, C<mu> dynamic viscosity in Pa s and C<roughness>
absolute roughness in m. C<darcy_weisbach> uses a supplied friction factor;
C<one_phase_dp> derives Reynolds number and uses the default dispatcher.

=head1 ERRORS

A non-zero status of the C library is thrown as an object of a subclass of
L<Math::RiceMath::FluidFriction::Error>: C<InvalidInput> (with C<position>
of the input), C<NoValue>, C<NullPointer>, C<Panic>, C<UnknownError> or
C<UnknownMethod>. A missing C library throws C<LibraryNotFound>. A wrong
number of arguments croaks.

=head1 LICENSE

MIT OR Apache-2.0

=cut
