package Math::RiceMath::FluidFriction::FFI;

use strict;
use warnings;

use File::Spec;
use Math::RiceMath::FluidFriction::Error;

our $VERSION = 'v0.1.1';

my $ERROR = 'Math::RiceMath::FluidFriction::Error';
my $PLATYPUS;

# Levels up to the repository root: FluidFriction, RiceMath, Math, lib, perl.
my $LEVELS_TO_ROOT = 5;

sub _default_path {
    my ( $volume, $dir ) = File::Spec->splitpath( File::Spec->rel2abs(__FILE__) );
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root = File::Spec->catdir( $dir, ( File::Spec->updir ) x $LEVELS_TO_ROOT );
    return File::Spec->catpath(
        $volume,
        File::Spec->catdir( $root, 'target', 'release' ),
        "libricemath_fluid_friction_capi.$ext"
    );
}

sub library_path {
    my $env     = $ENV{RICEMATH_FLUID_FRICTION_LIB};
    my $default = _default_path();
    if ( defined $env && -f $env ) {
        return $env;
    }
    if ( -f $default ) {
        return $default;
    }
    my $class = "${ERROR}::LibraryNotFound";
    my $given = $env // '(unset)';
    return $class->throw(
        reason => "library not found: RICEMATH_FLUID_FRICTION_LIB=$given; default path $default" );
}

sub platypus {
    if ( !$PLATYPUS ) {
        require FFI::Platypus;
        FFI::Platypus->VERSION(2.00);
        $PLATYPUS = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    }
    return $PLATYPUS;
}

# Binds rm_friction_<name>; the value type is double or float.
sub value_function {
    my ( $c_name, $names, $type ) = @_;
    my @args = ( ( map { $_ eq 'method' ? 'sint32' : $type } @{$names} ), "${type}*" );
    return platypus()->function( "rm_friction_$c_name" => \@args => 'sint32' );
}

sub throw_status {
    my ($status) = @_;
    my $p        = platypus();
    my $kind     = $p->function( rm_friction_status_kind => ['sint32'] => 'sint32' )->call($status);
    my $position
        = $p->function( rm_friction_status_input => ['sint32'] => 'sint32' )->call($status);
    my $name  = $p->function( rm_friction_status_name => ['sint32'] => 'string' )->call($status);
    my $class = $ERROR->class_for($name);
    return $class->throw(
        status    => $status,
        kind      => $kind,
        kind_name => $name,
        position  => $position,
    );
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidFriction::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the C library, makes the L<FFI::Platypus> object and binds
the functions. The path is C<RICEMATH_FLUID_FRICTION_LIB>, else an installed
C<Alien::RiceMath>, else the share directory, else C<FFI::CheckLib> and the
system library directories, else C<target/release/> under the repository
root. The file is a C<.so>, C<.dylib> or C<.dll> file, by platform. When
none exists, it throws
C<Math::RiceMath::FluidFriction::Error::LibraryNotFound>. The C library has
no record types: a value function returns a status and writes one number.
The subs are C<library_path>, C<platypus>, C<value_function> and C<throw_status>.

=cut
