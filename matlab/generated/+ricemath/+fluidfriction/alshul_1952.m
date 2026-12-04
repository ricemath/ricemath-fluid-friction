function value = alshul_1952(re, ed)
% ALSHUL_1952 Evaluate alshul_1952.
%   value = ricemath.fluidfriction.alshul_1952(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('alshul_1952', re, ed);
end
