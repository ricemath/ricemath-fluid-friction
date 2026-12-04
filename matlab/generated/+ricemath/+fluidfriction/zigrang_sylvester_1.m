function value = zigrang_sylvester_1(re, ed)
% ZIGRANG_SYLVESTER_1 Evaluate zigrang_sylvester_1.
%   value = ricemath.fluidfriction.zigrang_sylvester_1(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('zigrang_sylvester_1', re, ed);
end
