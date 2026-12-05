package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gxms;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
my %listed;
while ( my $line = <$fh> ) {
    $line =~ s/\s+\z//xms;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $fh or croak "MANIFEST: $!";

for my $f ( sort keys %on_disk ) {
    ok( $listed{$f}, "$f is in MANIFEST" );
}
for my $f ( sort keys %listed ) {
    ok( -f File::Spec->catfile( $root, $f ), "$f exists" );
}

open my $cg, '<', File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' )
    or croak "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$cg> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) {
        $cargo_version = $1;
        last;
    }
}
close $cg or croak "Cargo.toml: $!";

ok( lives { require Math::RiceMath::FluidFriction; 1 }, 'module loads' );
is( $Math::RiceMath::FluidFriction::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );

done_testing;

1;
