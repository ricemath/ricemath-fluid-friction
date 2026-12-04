function value = manadilli_1997(re, ed)
% MANADILLI_1997 Evaluate manadilli_1997.
%   value = ricemath.fluidfriction.manadilli_1997(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('manadilli_1997', re, ed);
end
