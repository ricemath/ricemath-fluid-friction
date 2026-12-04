function result = shacham_1980(re, ed)
% SHACHAM_1980 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.shacham_1980(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('shacham_1980', re, ed);
end
