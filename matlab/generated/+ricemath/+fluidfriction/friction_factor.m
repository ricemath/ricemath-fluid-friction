function value = friction_factor(re, ed)
% FRICTION_FACTOR Evaluate friction_factor.
%   value = ricemath.fluidfriction.friction_factor(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('friction_factor', re, ed);
end
