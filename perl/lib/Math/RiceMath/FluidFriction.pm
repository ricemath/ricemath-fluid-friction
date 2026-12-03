package Math::RiceMath::FluidFriction;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::FluidFriction::FFI;

our $VERSION = '0.1.0';

# One line per public function: name, C name, argument names.
# Each line makes the f64 function and the _f32 twin.
my @TABLE = (
    [ colebrook           => 'colebrook',           [qw(re ed)] ],
    [ moody               => 'moody',               [qw(re ed)] ],
    [ alshul_1952         => 'alshul_1952',         [qw(re ed)] ],
    [ wood_1966           => 'wood_1966',           [qw(re ed)] ],
    [ churchill_1973      => 'churchill_1973',      [qw(re ed)] ],
    [ eck_1973            => 'eck_1973',            [qw(re ed)] ],
    [ jain_1976           => 'jain_1976',           [qw(re ed)] ],
    [ swamee_jain_1976    => 'swamee_jain_1976',    [qw(re ed)] ],
    [ churchill_1977      => 'churchill_1977',      [qw(re ed)] ],
    [ chen_1979           => 'chen_1979',           [qw(re ed)] ],
    [ round_1980          => 'round_1980',          [qw(re ed)] ],
    [ shacham_1980        => 'shacham_1980',        [qw(re ed)] ],
    [ barr_1981           => 'barr_1981',           [qw(re ed)] ],
    [ zigrang_sylvester_1 => 'zigrang_sylvester_1', [qw(re ed)] ],
    [ zigrang_sylvester_2 => 'zigrang_sylvester_2', [qw(re ed)] ],
    [ haaland             => 'haaland',             [qw(re ed)] ],
    [ serghides_1         => 'serghides_1',         [qw(re ed)] ],
    [ serghides_2         => 'serghides_2',         [qw(re ed)] ],
    [ tsal_1989           => 'tsal_1989',           [qw(re ed)] ],
    [ manadilli_1997      => 'manadilli_1997',      [qw(re ed)] ],
    [ romeo_2002          => 'romeo_2002',          [qw(re ed)] ],
);

our @EXPORT_OK = map { ( $_->[0], "$_->[0]_f32" ) } @TABLE;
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
        $bound //= Math::RiceMath::FluidFriction::FFI::value_function( "$c_name$suffix", $count,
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
L<FFI::Platypus>. Each function takes the Reynolds number C<re> and the
relative roughness C<ed> and returns the Darcy friction factor. Each function
has an C<_f32> twin that works in single precision. The C library is a build
product: set C<RICEMATH_FLUID_FRICTION_LIB> to its path, or build it with
C<cargo build --release -p ricemath-fluid-friction-capi>.

=head1 FUNCTIONS

=head2 colebrook(re, ed)

The exact Colebrook solution. Also C<colebrook_f32>.

=head2 moody(re, ed)

The Moody correlation. Also C<moody_f32>.

=head2 alshul_1952(re, ed)

The Alshul correlation of 1952. Also C<alshul_1952_f32>.

=head2 wood_1966(re, ed)

The Wood correlation of 1966. Also C<wood_1966_f32>.

=head2 churchill_1973(re, ed)

The Churchill correlation of 1973. Also C<churchill_1973_f32>.

=head2 eck_1973(re, ed)

The Eck correlation of 1973. Also C<eck_1973_f32>.

=head2 jain_1976(re, ed)

The Jain correlation of 1976. Also C<jain_1976_f32>.

=head2 swamee_jain_1976(re, ed)

The Swamee-Jain correlation of 1976. Also C<swamee_jain_1976_f32>.

=head2 churchill_1977(re, ed)

The Churchill correlation of 1977. Also C<churchill_1977_f32>.

=head2 chen_1979(re, ed)

The Chen correlation of 1979. Also C<chen_1979_f32>.

=head2 round_1980(re, ed)

The Round correlation of 1980. Also C<round_1980_f32>.

=head2 shacham_1980(re, ed)

The Shacham correlation of 1980. Also C<shacham_1980_f32>.

=head2 barr_1981(re, ed)

The Barr correlation of 1981. Also C<barr_1981_f32>.

=head2 zigrang_sylvester_1(re, ed)

The first Zigrang-Sylvester correlation. Also C<zigrang_sylvester_1_f32>.

=head2 zigrang_sylvester_2(re, ed)

The second Zigrang-Sylvester correlation. Also C<zigrang_sylvester_2_f32>.

=head2 haaland(re, ed)

The Haaland correlation. Also C<haaland_f32>.

=head2 serghides_1(re, ed)

The first Serghides correlation. Also C<serghides_1_f32>.

=head2 serghides_2(re, ed)

The second Serghides correlation. Also C<serghides_2_f32>.

=head2 tsal_1989(re, ed)

The Tsal correlation of 1989. Also C<tsal_1989_f32>.

=head2 manadilli_1997(re, ed)

The Manadilli correlation of 1997. Also C<manadilli_1997_f32>.

=head2 romeo_2002(re, ed)

The Romeo correlation of 2002. Also C<romeo_2002_f32>.

=head1 ERRORS

A non-zero status of the C library is thrown as an object of a subclass of
L<Math::RiceMath::FluidFriction::Error>: C<InvalidInput> (with C<position>
of the input), C<NoValue>, C<NullPointer>, C<Panic>, C<UnknownError> or
C<UnknownMethod>. A missing C library throws C<LibraryNotFound>. A wrong
number of arguments croaks.

=head1 LICENSE

MIT OR Apache-2.0

=cut
