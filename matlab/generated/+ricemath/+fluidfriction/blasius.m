function result = blasius(re)
% BLASIUS Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.blasius(re)
%   re: Reynolds number (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('blasius', re);
end
