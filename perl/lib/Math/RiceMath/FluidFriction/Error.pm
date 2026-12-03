package Math::RiceMath::FluidFriction::Error;

use strict;
use warnings;

use Carp qw(croak);

use overload
    q{""}    => \&message,
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS = qw(status kind kind_name field reason position);

for my $name (@FIELDS) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors are made in a loop
    no strict 'refs';
    *{$name} = sub { return $_[0]->{$name} };
}

# One subclass per C kind name, and one for a missing library.
my %SUBCLASS = (
    invalid_input  => 'InvalidInput',
    no_value       => 'NoValue',
    null_pointer   => 'NullPointer',
    panic          => 'Panic',
    unknown_error  => 'UnknownError',
    unknown_method => 'UnknownMethod',
);

for my $suffix ( values %SUBCLASS, 'LibraryNotFound' ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- classes are made in a loop
    no strict 'refs';
    @{ __PACKAGE__ . "::${suffix}::ISA" } = (__PACKAGE__);
}

sub new {
    my ( $class, %args ) = @_;
    return bless {%args}, $class;
}

sub throw {
    my ( $class, %args ) = @_;
    croak $class->new(%args);
}

sub class_for {
    my ( $class, $kind_name ) = @_;
    my $suffix = $SUBCLASS{ $kind_name // q{} };
    return defined $suffix ? "${class}::${suffix}" : $class;
}

sub message {
    my ($self) = @_;
    my $text = $self->{reason} // $self->{kind_name} // 'error';
    if ( defined $self->{position} && $self->{position} >= 0 ) {
        $text .= " at input $self->{position}";
    }
    if ( defined $self->{status} ) {
        $text .= " (status $self->{status})";
    }
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::FluidFriction::Error - error classes of the fluid friction functions

=head1 SYNOPSIS

    use Math::RiceMath::FluidFriction qw(colebrook);
    my $f = eval { colebrook( -1, 0 ) };
    if ( ref $@ && $@->isa('Math::RiceMath::FluidFriction::Error::InvalidInput') ) {
        print $@->position, "\n";
    }

=head1 DESCRIPTION

A non-zero status of the C library is thrown as an object of one subclass per
kind: C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic>, C<UnknownError>
and C<UnknownMethod>. C<LibraryNotFound> is thrown when the C library is
missing. The object stringifies to its message.

=head1 METHODS

=head2 status

The status code of the C library, or undef.

=head2 kind

The low byte of the status: the kind of the error.

=head2 kind_name

The name of the kind, such as C<invalid_input>.

=head2 field

The name of the input. The C library gives no name: undef.

=head2 reason

The reason text. The C library gives no text: undef except for C<LibraryNotFound>.

=head2 position

The zero-based position of the invalid input, or -1 or undef when absent.

=head2 throw

Class method: throws a new object with the given fields.

=head2 message

The text that the object has as a string.

=cut
