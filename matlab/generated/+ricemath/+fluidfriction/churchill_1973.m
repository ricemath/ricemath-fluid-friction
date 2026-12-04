function value = churchill_1973(re, ed)
% CHURCHILL_1973 Evaluate churchill_1973.
%   value = ricemath.fluidfriction.churchill_1973(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('churchill_1973', re, ed);
end
