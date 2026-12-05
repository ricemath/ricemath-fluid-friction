package Math::RiceMath::FluidFriction;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::FluidFriction - Darcy friction factor correlations over the C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidFriction;
    print $Math::RiceMath::FluidFriction::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-fluid-friction crate with
L<FFI::Platypus>. Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
