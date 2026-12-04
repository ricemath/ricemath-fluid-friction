function result = sonnad_goudar_2006(re, ed)
% SONNAD_GOUDAR_2006 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.sonnad_goudar_2006(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('sonnad_goudar_2006', re, ed);
end
