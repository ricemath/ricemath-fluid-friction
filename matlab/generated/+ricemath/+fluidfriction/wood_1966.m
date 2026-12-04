function value = wood_1966(re, ed)
% WOOD_1966 Evaluate wood_1966.
%   value = ricemath.fluidfriction.wood_1966(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('wood_1966', re, ed);
end
