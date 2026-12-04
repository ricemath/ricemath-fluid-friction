function value = brkic_2011_2(re, ed)
% BRKIC_2011_2 Evaluate brkic_2011_2.
%   value = ricemath.fluidfriction.brkic_2011_2(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('brkic_2011_2', re, ed);
end
