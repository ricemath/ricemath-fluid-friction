function result = swamee_jain_1976(re, ed)
% SWAMEE_JAIN_1976 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.swamee_jain_1976(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('swamee_jain_1976', re, ed);
end
