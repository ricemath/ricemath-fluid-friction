function value = prandtl_von_karman_nikuradse(re)
% PRANDTL_VON_KARMAN_NIKURADSE Evaluate prandtl_von_karman_nikuradse.
%   value = ricemath.fluidfriction.prandtl_von_karman_nikuradse(re)
%   re: Reynolds number (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('prandtl_von_karman_nikuradse', re);
end
