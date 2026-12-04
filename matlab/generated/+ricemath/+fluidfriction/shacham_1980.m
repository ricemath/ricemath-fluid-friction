function value = shacham_1980(re, ed)
% SHACHAM_1980 Evaluate shacham_1980.
%   value = ricemath.fluidfriction.shacham_1980(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('shacham_1980', re, ed);
end
