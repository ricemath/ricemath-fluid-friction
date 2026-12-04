function value = romeo_2002(re, ed)
% ROMEO_2002 Evaluate romeo_2002.
%   value = ricemath.fluidfriction.romeo_2002(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('romeo_2002', re, ed);
end
