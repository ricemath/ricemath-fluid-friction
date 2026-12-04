function value = fang_2011(re, ed)
% FANG_2011 Evaluate fang_2011.
%   value = ricemath.fluidfriction.fang_2011(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('fang_2011', re, ed);
end
