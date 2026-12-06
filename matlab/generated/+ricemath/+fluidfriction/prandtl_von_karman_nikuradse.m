function [result, err] = prandtl_von_karman_nikuradse(re)
% PRANDTL_VON_KARMAN_NIKURADSE Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.prandtl_von_karman_nikuradse(re)
%   re: Reynolds number (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('prandtl_von_karman_nikuradse', re);
    else
        [result, err] = ricemath_fluidfriction_call('prandtl_von_karman_nikuradse', re);
    end
end
