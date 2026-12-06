function [result, err] = zigrang_sylvester_2(re, ed)
% ZIGRANG_SYLVESTER_2 Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.zigrang_sylvester_2(re, ed)
%   re: Reynolds number (unitless); real array.
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('zigrang_sylvester_2', re, ed);
    else
        [result, err] = ricemath_fluidfriction_call('zigrang_sylvester_2', re, ed);
    end
end
