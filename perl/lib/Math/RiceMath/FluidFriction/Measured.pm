package Math::RiceMath::FluidFriction::Measured;

use strict;
use warnings;

use Carp         qw(carp croak);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::FluidFriction::Error;
use Math::RiceMath::FluidFriction::FFI;

our $VERSION = 'v0.1.2';

my $ERROR = 'Math::RiceMath::FluidFriction::Error';

# Status kinds of the C uncertainty interface.
my ( $BAD_STD_DEV, $BAD_CORRELATION, $UNAVAILABLE ) = ( 7, 8, 9 );
my ( $NOTE_NEAR_LIMIT, $NOTE_UNAVAILABLE ) = ( 1, 2 );

my %BOUND;

sub has_reference {
    my @list = @_;
    for my $arg (@list) {
        return 1 if ref $arg;
    }
    return 0;
}

sub _fail {
    my ( $suffix, $name, $reason, $position ) = @_;
    my $class = "${ERROR}::$suffix";
    return $class->throw(
        kind_name => $name,
        reason    => $reason,
        position  => $position,
        field     => $name eq 'bad_std_dev' ? 'std_dev' : undef,
    );
}

sub _finite {
    my ($x) = @_;
    return looks_like_number($x) && $x == $x && $x != 9**9**9 && $x != -9**9**9;
}

# Returns the nominal value and the deviation of one argument.
sub _read {
    my ( $arg, $name, $position ) = @_;
    if ( !ref $arg ) {
        if ( !looks_like_number($arg) ) {
            _fail( 'InvalidInput', 'invalid_input', "invalid input $name: not a number",
                $position );
        }
        return ( $arg + 0, 0 );
    }
    if ( blessed $arg && ( $arg->can('nominal') || $arg->can('std_dev') ) ) {
        _fail(
            'InvalidInput',
            'invalid_input',
            "invalid input $name: RiceMath Uncertain objects are not accepted because"
                . ' the correlation between inputs would be lost;'
                . ' pass { value => ..., std_dev => ... } records',
            $position
        );
    }
    if ( ref $arg ne 'HASH' || !exists $arg->{value} ) {
        _fail( 'InvalidInput', 'invalid_input',
            "invalid input $name: expected a number or { value => ..., std_dev => ... }",
            $position );
    }
    my $value = $arg->{value};
    if ( ref $value || !looks_like_number($value) ) {
        _fail( 'InvalidInput', 'invalid_input', "invalid input $name: value is not a number",
            $position );
    }
    my $dev = exists $arg->{std_dev} ? $arg->{std_dev} : 0;
    if ( ref $dev || !_finite($dev) || $dev < 0 ) {
        _fail( 'BadStdDev', 'bad_std_dev',
            "bad std_dev for input $name: std_dev must be finite and not negative", $position );
    }
    return ( $value + 0, $dev + 0 );
}

sub _bind {
    my ( $c_name, $suffix, $type, $method ) = @_;
    my $key = "$c_name$suffix";
    $BOUND{$key} //= Math::RiceMath::FluidFriction::FFI::platypus()->function(
        "rm_friction_${c_name}_propagate$suffix" => [
            ( $method ? ('sint32') : () ),
            ('opaque') x 3,
            "${type}*", "${type}*", 'sint32*', 'opaque', 'opaque'
        ] => 'sint32'
    );
    return $BOUND{$key};
}

# Evaluates one function whose arguments include records. Returns a hash reference.
sub evaluate {
    my ( $meta, @args ) = @_;
    my ( $label, $c_name, $names, $type, $suffix ) = @{$meta};
    if ( $c_name =~ m{_laminar_product\z}xms ) {
        croak "$label has no measured form; pass plain numbers";
    }
    my $method = $c_name eq 'friction_factor_with';
    my @names  = @{$names};
    my @head;
    if ($method) {
        @head = ( shift @args );
        shift @names;
    }
    my ( @x, @s );
    for my $i ( 0 .. $#args ) {
        my ( $v, $d ) = _read( $args[$i], $names[$i], $i );
        push @x, $v;
        push @s, $d;
    }
    require FFI::Platypus::Buffer;
    my $pack = $type eq 'float' ? 'f*' : 'd*';
    my $size = $type eq 'float' ? 4    : 8;
    my $xb   = pack $pack, @x;
    my $sb   = pack $pack, @s;
    my $gb   = "\0" x ( $size * scalar @x );
    my ( $value, $dev, $note ) = ( 0, 0, 0 );
    my $status = _bind( $c_name, $suffix, $type, $method )->call(
        @head,
        ( scalar FFI::Platypus::Buffer::scalar_to_buffer($xb) ),
        ( scalar FFI::Platypus::Buffer::scalar_to_buffer($sb) ),
        undef,
        \$value,
        \$dev,
        \$note,
        ( scalar FFI::Platypus::Buffer::scalar_to_buffer($gb) ),
        undef
    );

    if ( $status != 0 ) {
        my $kind = $status & 255;
        my $at   = ( $status >> 8 ) - 1;
        my $name = $at >= 0 && $at < @names ? $names[$at] : undef;
        if ( $kind == $BAD_STD_DEV ) {
            _fail( 'BadStdDev', 'bad_std_dev',
                'bad std_dev' . ( defined $name ? " for input $name" : q{} ), $at );
        }
        if ( $kind == $BAD_CORRELATION ) {
            _fail( 'BadCorrelation', 'bad_correlation', 'bad correlation', undef );
        }
        if ( $kind == $UNAVAILABLE ) {
            _fail( 'Unavailable', 'unavailable', "$label: output unavailable near a seam", undef );
        }
        Math::RiceMath::FluidFriction::FFI::throw_status($status);
    }
    my $where = ( $note >> 8 ) - 1;
    my $input = $where >= 0 && $where < @names ? $names[$where] : 'input';
    if ( ( $note & 255 ) == $NOTE_UNAVAILABLE ) {
        _fail(
            'Unavailable',
            'unavailable',
            "$label: value is unavailable because a seam lies within two standard deviations"
                . " of input $input and the step is larger than 0.01 of the deviation",
            $where >= 0 ? $where : undef
        );
    }
    if ( ( $note & 255 ) == $NOTE_NEAR_LIMIT ) {
        carp "near_limit: input $input is within two standard deviations of a limit";
    }
    return {
        value       => $value,
        std_dev     => $dev,
        gradient    => [ unpack $pack, $gb ],
        unavailable => {},
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidFriction::Measured - measured inputs for the fluid friction functions

=head1 DESCRIPTION

Internal. The numeric path of each function calls this module only when an argument is a
reference. An argument is a number (exact) or a hash with the keys C<value> and C<std_dev>.
Inputs are independent. The result is a hash reference with C<value>, C<std_dev>, C<gradient>
(one partial derivative for each input, in argument order) and C<unavailable> (output name to
reason; empty when the output is available). An unavailable output makes the call fail, because
each function has one output. A near limit is reported through C<carp> with the text
C<near_limit>.

=cut
