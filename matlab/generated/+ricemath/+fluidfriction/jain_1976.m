function value = jain_1976(re, ed)
% JAIN_1976 Evaluate jain_1976.
%   value = ricemath.fluidfriction.jain_1976(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('jain_1976', re, ed);
end
