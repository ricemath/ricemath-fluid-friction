function result = darcy_weisbach(fd, l, d, rho, v)
% DARCY_WEISBACH Compute pressure drop (Pa).
%   result = ricemath.fluidfriction.darcy_weisbach(fd, l, d, rho, v)
%   fd: Darcy factor (unitless); real array.
%   l: length (m); real array.
%   d: diameter (m); real array.
%   rho: density (kg/m^3); real array.
%   v: velocity (m/s); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('darcy_weisbach', fd, l, d, rho, v);
end
