function value = friction_factor_with(method, re, ed)
% FRICTION_FACTOR_WITH Evaluate friction_factor_with.
%   value = ricemath.fluidfriction.friction_factor_with(method, re, ed)
%   method: C method number (integer 0..33).
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('friction_factor_with', method, re, ed);
end
