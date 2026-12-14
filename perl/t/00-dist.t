package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use version 0.9913;
use File::Spec;
use FindBin qw($Bin);

my $root = File::Spec->catdir( $Bin, File::Spec->updir );

my %on_disk;
my $metadata = qr{ (?: META[.](?:yml|json) | MYMETA[.].* ) }xms;
my $build    = qr{ (?: Makefile(?:[.]old)? | pm_to_blib | blib/ .* ) }xms;
my $archive  = qr{ (?: MANIFEST[.]bak | [^/]* [.]tar[.]gz ) }xms;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gxms;

            # Files that make and the dist step generate are not part of the manifest.
            return if $rel =~ m{\A (?: $metadata | $build | $archive ) \z}xms;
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

ok( lives { require Math::RiceMath::FluidFriction; 1 },          'module loads' );
ok( version::is_strict($Math::RiceMath::FluidFriction::VERSION), 'VERSION is a strict version' );

# The Cargo.toml file exists only in a repository checkout.
my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
if ( -f $cargo ) {
    open my $cg, '<', $cargo or croak "Cargo.toml: $!";
    my $cargo_version;
    while ( my $line = <$cg> ) {
        if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) {
            $cargo_version = $1;
            last;
        }
    }
    close $cg or croak "Cargo.toml: $!";
    my $perl_version = $Math::RiceMath::FluidFriction::VERSION;
    $perl_version =~ s/\A v//xms;
    is( $perl_version, $cargo_version, 'VERSION equals Cargo.toml' );
}

done_testing;

1;
