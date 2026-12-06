function [result, err] = blasius(re)
% BLASIUS Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.blasius(re)
%   re: Reynolds number (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('blasius', re);
    else
        [result, err] = ricemath_fluidfriction_call('blasius', re);
    end
end
