function value = papaevangelo_2010(re, ed)
% PAPAEVANGELO_2010 Evaluate papaevangelo_2010.
%   value = ricemath.fluidfriction.papaevangelo_2010(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('papaevangelo_2010', re, ed);
end
