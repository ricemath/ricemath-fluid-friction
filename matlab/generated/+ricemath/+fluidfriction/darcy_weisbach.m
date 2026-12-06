function [result, err] = darcy_weisbach(fd, l, d, rho, v)
% DARCY_WEISBACH Compute pressure drop (Pa).
%   result = ricemath.fluidfriction.darcy_weisbach(fd, l, d, rho, v)
%   fd: Darcy factor (unitless); real array.
%   l: length (m); real array.
%   d: diameter (m); real array.
%   rho: density (kg/m^3); real array.
%   v: velocity (m/s); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('darcy_weisbach', fd, l, d, rho, v);
    else
        [result, err] = ricemath_fluidfriction_call('darcy_weisbach', fd, l, d, rho, v);
    end
end
