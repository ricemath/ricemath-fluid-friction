function value = churchill_1977(re, ed)
% CHURCHILL_1977 Evaluate churchill_1977.
%   value = ricemath.fluidfriction.churchill_1977(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('churchill_1977', re, ed);
end
