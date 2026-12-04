function result = laminar(re)
% LAMINAR Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.laminar(re)
%   re: Reynolds number (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('laminar', re);
end
