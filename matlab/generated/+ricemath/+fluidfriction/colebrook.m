function value = colebrook(re, ed)
% COLEBROOK Evaluate colebrook.
%   value = ricemath.fluidfriction.colebrook(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('colebrook', re, ed);
end
