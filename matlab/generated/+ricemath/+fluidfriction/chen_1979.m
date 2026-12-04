function result = chen_1979(re, ed)
% CHEN_1979 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.chen_1979(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('chen_1979', re, ed);
end
