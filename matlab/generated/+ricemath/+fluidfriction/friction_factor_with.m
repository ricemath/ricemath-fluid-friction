function result = friction_factor_with(method, re, ed)
% FRICTION_FACTOR_WITH Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.friction_factor_with(method, re, ed)
%   method: method number (integer); real array.
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('friction_factor_with', method, re, ed);
end
