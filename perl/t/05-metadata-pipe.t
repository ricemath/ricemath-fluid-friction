package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay                        qw(read_results from_bits);
use Math::RiceMath::FluidFriction qw(method_count method_name pipe_pressure_drop darcy_weisbach);

# Given the replay method names, when queried, then native metadata covers each distinct method.
my @methods = qw(laminar colebrook clamond blasius prandtl_von_karman_nikuradse
    von_karman moody alshul_1952 wood_1966 churchill_1973 eck_1973 jain_1976
    swamee_jain_1976 churchill_1977 chen_1979 round_1980 shacham_1980 barr_1981
    zigrang_sylvester_1 zigrang_sylvester_2 haaland serghides_1 serghides_2 tsal_1989
    manadilli_1997 romeo_2002 sonnad_goudar_2006 rao_kumar_2007 buzzelli_2008
    avci_karagoz_2009 papaevangelo_2010 brkic_2011_1 brkic_2011_2 fang_2011);
is( method_count(), scalar @methods, 'method count' );

for my $i ( 0 .. $#methods ) {
    is( method_name($i), $methods[$i], "method $i" );
}
for my $bad ( -1, method_count(), 0.5, 'bad', undef, [] ) {
    ok( dies { method_name($bad) }, 'invalid identifier rejected' );
}
ok( dies { method_count(0) },      'count arity' );
ok( dies { method_name() },        'name arity' );
ok( dies { pipe_pressure_drop() }, 'pipe arity' );

# Given valid and invalid pipe inputs, when called, then regimes and native errors are preserved.
my $laminar = pipe_pressure_drop( 1e-6, 1000, 1, 0.01, 0, 1, 1 );
is( $laminar->{regime}, 0, 'laminar regime' );
my @args = ( 0.005, 1000, 0.001, 0.1, 0, 10, 1 );
my $pipe = pipe_pressure_drop(@args);
is( $pipe->{regime}, 1, 'turbulent regime' );
is( $pipe->{pressure_drop},
    darcy_weisbach( $pipe->{friction_factor}, $args[5], $args[3], $args[1], $pipe->{velocity} ),
    'native pressure bits'
);
for my $i ( 0 .. $#args ) {
    my @bad = @args;
    $bad[$i] = -1;
    isa_ok(
        dies { pipe_pressure_drop(@bad) },
        ['Math::RiceMath::FluidFriction::Error::InvalidInput'],
        "invalid input $i"
    );
}
my @rough = @args;
$rough[4] = $rough[3];
isa_ok(
    dies { pipe_pressure_drop(@rough) },
    ['Math::RiceMath::FluidFriction::Error::InvalidInput'],
    'roughness below diameter'
);

# Given native pressure replay data, when volume flow is derived, then the compound pressure agrees.
my $path = $ENV{RICEMATH_FLUID_FRICTION_RESULTS};
SKIP: {
    skip( 'native replay data not supplied outside the repository', 1 ) if !defined $path;
    my ($rows) = read_results($path);
    my $checked = 0;
    for my $row ( @{$rows} ) {
        next if $row->{prec} ne 'f64' || $row->{name} ne 'one_phase_dp' || $row->{status} != 0;
        my @input = map { from_bits( 'f64', $row->{bits}{$_} ) } qw(m rho mu d roughness l);
        next if $input[4] >= $input[3];
        my $r        = pipe_pressure_drop( $input[0] / $input[1], @input[ 1 .. 5 ], 1 );
        my $expected = from_bits( 'f64', $row->{value} );
        is( $r->{pressure_drop},
            float( $expected, tolerance => abs($expected) * 1e-12 ),
            'pressure replay'
        );
        is( $r->{head_loss},         $r->{pressure_drop} / $input[1], 'head loss' );
        is( $r->{pressure_gradient}, $r->{pressure_drop} / $input[5], 'pressure gradient' );
        is( $r->{pumping_power},     $r->{pressure_drop} * ( $input[0] / $input[1] ), 'power' );
        $checked++;
    }
    ok( $checked > 0, 'pressure replay rows exercised' );
}

done_testing;

1;
