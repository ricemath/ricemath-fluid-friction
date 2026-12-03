use strict;
use warnings;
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

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my %listed = map { s/\s+\z//xms; ( $_ => 1 ) } grep { /\S/xms } <$fh>;
close $fh;

for my $f ( sort keys %on_disk ) {
    ok( $listed{$f}, "$f is in MANIFEST" );
}
for my $f ( sort keys %listed ) {
    ok( -f File::Spec->catfile( $root, $f ), "$f exists" );
}

open my $cg, '<', File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' )
    or die "Cargo.toml: $!";
my $cargo_version;
while ( my $line = <$cg> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $cargo_version = $1; last; }
}
close $cg;

require_ok('Math::RiceMath::FluidFriction');
is( $Math::RiceMath::FluidFriction::VERSION, $cargo_version, 'VERSION equals Cargo.toml' );

done_testing;
