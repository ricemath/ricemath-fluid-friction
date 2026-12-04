function value = eck_1973(re, ed)
% ECK_1973 Evaluate eck_1973.
%   value = ricemath.fluidfriction.eck_1973(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('eck_1973', re, ed);
end
