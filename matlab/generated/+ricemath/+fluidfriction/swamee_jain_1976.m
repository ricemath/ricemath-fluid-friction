function value = swamee_jain_1976(re, ed)
% SWAMEE_JAIN_1976 Evaluate swamee_jain_1976.
%   value = ricemath.fluidfriction.swamee_jain_1976(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('swamee_jain_1976', re, ed);
end
