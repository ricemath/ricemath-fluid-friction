function result = papaevangelo_2010(re, ed)
% PAPAEVANGELO_2010 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.papaevangelo_2010(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('papaevangelo_2010', re, ed);
end
