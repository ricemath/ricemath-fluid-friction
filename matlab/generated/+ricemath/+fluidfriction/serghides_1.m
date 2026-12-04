function value = serghides_1(re, ed)
% SERGHIDES_1 Evaluate serghides_1.
%   value = ricemath.fluidfriction.serghides_1(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('serghides_1', re, ed);
end
