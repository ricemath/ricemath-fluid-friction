function value = zigrang_sylvester_2(re, ed)
% ZIGRANG_SYLVESTER_2 Evaluate zigrang_sylvester_2.
%   value = ricemath.fluidfriction.zigrang_sylvester_2(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('zigrang_sylvester_2', re, ed);
end
