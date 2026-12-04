function value = version()
% VERSION Return the C library version string.
%   value = ricemath.fluidfriction.version()
%   No inputs; output is text.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('version');
end
