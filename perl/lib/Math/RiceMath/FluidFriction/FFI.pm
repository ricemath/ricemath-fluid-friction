package Math::RiceMath::FluidFriction::FFI;

use strict;
use warnings;

use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::FluidFriction::Error;

our $VERSION = '0.1.0';

my $ERROR = 'Math::RiceMath::FluidFriction::Error';
my $PLATYPUS;

# Directory levels from this file up to the repository root:
# FluidFriction, RiceMath, Math, lib, perl.
my $LEVELS_TO_ROOT = 5;

sub _default_path {
    my ( $volume, $dir ) = File::Spec->splitpath( File::Spec->rel2abs(__FILE__) );
    my $ext = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root = File::Spec->catdir( $dir, ( File::Spec->updir ) x $LEVELS_TO_ROOT );
    return File::Spec->catpath( $volume,
        File::Spec->catdir( $root, 'target', 'release' ),
        "libricemath_fluid_friction_capi.$ext" );
}

sub library_path {
    my $env = $ENV{RICEMATH_FLUID_FRICTION_LIB};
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
        $PLATYPUS = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    }
    return $PLATYPUS;
}

# Binds rm_friction_<name>; the value type is double or float.
sub value_function {
    my ( $c_name, $arity, $type ) = @_;
    my @args = ( ($type) x $arity, "${type}*" );
    return platypus()->function( "rm_friction_$c_name" => \@args => 'int32' );
}

sub throw_status {
    my ($status) = @_;
    my $p        = platypus();
    my $kind     = $p->function( rm_friction_status_kind  => ['int32'] => 'int32' )->call($status);
    my $position = $p->function( rm_friction_status_input => ['int32'] => 'int32' )->call($status);
    my $name     = $p->function( rm_friction_status_name  => ['int32'] => 'string' )->call($status);
    my $class    = $ERROR->class_for($name);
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
the functions. The path is C<RICEMATH_FLUID_FRICTION_LIB>, else
C<target/release/libricemath_fluid_friction_capi.so> (C<.dylib> on macOS)
under the repository root. When neither exists, it throws
C<Math::RiceMath::FluidFriction::Error::LibraryNotFound>. The C library has
no record types: a value function returns a status and writes one number.

=head2 library_path

The path of the C library.

=head2 platypus

The shared L<FFI::Platypus> object.

=head2 value_function

Binds a value function of the C library.

=head2 throw_status

Throws the error class of a non-zero status.

=cut
