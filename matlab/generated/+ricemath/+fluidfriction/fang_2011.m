function result = fang_2011(re, ed)
% FANG_2011 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.fang_2011(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('fang_2011', re, ed);
end
