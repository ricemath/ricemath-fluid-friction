function value = rao_kumar_2007(re, ed)
% RAO_KUMAR_2007 Evaluate rao_kumar_2007.
%   value = ricemath.fluidfriction.rao_kumar_2007(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('rao_kumar_2007', re, ed);
end
