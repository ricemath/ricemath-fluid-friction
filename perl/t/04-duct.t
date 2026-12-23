package main;

use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::FluidFriction qw(:all laminar_transition_pipe);

my $root = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
my $file = File::Spec->catfile( $root, 'tests', 'data', 'duct_laminar.tsv' );
if ( !-f $file ) {
    plan( skip_all => 'repository checkout required' );
}

# Given the reference file of the Rust test, when each row runs, then the result is inside the
# tolerance that the header of the file declares.
open my $fh, '<', $file or croak "$file: $!";
my @lines = <$fh>;
close $fh or croak "$file: $!";
my ($rule)
    = map { /^\#\ O:\ (\d+)\ eps\ relative\ f64;\ (\d+)\ eps\ f32/xms ? [ $1, $2 ] : () } @lines;
my $eps64 = 2**-52;
my $eps32 = 2**-23;
my $count = 0;

for my $line (@lines) {
    chomp $line;
    next if $line =~ /^\#/xms || $line =~ /^function/xms;
    my ( $name, $a, $b, $o ) = split /\t/xms, $line;
    my $fn  = \&{"Math::RiceMath::FluidFriction::$name"};
    my $f32 = \&{"Math::RiceMath::FluidFriction::${name}_f32"};
    my @in  = $name =~ /_hydraulic_diameter$/xms ? ( $a, $b ) : ($a);
    $count++;
    my $got = $fn->(@in);
    ok( abs( $got - $o ) <= $rule->[0] * $eps64 * abs $o, "$name(@in)" );
    my @in32 = map { unpack 'f', pack 'f', $_ } @in;

    if ( !grep { $in32[$_] != $in[$_] } 0 .. $#in ) {
        my $got32 = $f32->(@in);
        ok( abs( $got32 - $o ) <= $rule->[1] * $eps32 * abs $o, "${name}_f32(@in)" );
    }
}
ok( $count > 50, 'the file holds all four functions' );

# Given an invalid input, when the function runs, then it throws InvalidInput.
for my $case (
    [ rectangular_laminar_product    => -0.1 ],
    [ rectangular_laminar_product    =>  1.5 ],
    [ annular_laminar_product        =>  1 ],
    [ rectangular_hydraulic_diameter => 0, 1 ],
    [ annular_hydraulic_diameter     => 1, 0.5 ],
    )
{
    my ( $name, @in ) = @{$case};
    my $fn  = \&{"Math::RiceMath::FluidFriction::$name"};
    my $err = dies { $fn->(@in) };
    isa_ok( $err, ['Math::RiceMath::FluidFriction::Error::InvalidInput'], "$name(@in)" );
}

is( laminar_transition_pipe(), 2040, 'transition Reynolds number' );
like( dies { laminar_transition_pipe(1) }, qr/expects\ 0\ arguments/xms, 'wrong count' );

done_testing;

1;
