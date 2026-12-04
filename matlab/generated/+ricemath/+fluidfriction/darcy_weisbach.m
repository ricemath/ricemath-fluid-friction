function value = darcy_weisbach(fd, l, d, rho, v)
% DARCY_WEISBACH Evaluate darcy_weisbach.
%   value = ricemath.fluidfriction.darcy_weisbach(fd, l, d, rho, v)
%   fd: Darcy friction factor (unitless).
%   l: length (m).
%   d: diameter (m).
%   rho: density (kg/m^3).
%   v: velocity (m/s).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: pressure drop (Pa).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('darcy_weisbach', fd, l, d, rho, v);
end
