function result = churchill_1977(re, ed)
% CHURCHILL_1977 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.churchill_1977(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('churchill_1977', re, ed);
end
