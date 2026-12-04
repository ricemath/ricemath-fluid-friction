function value = barr_1981(re, ed)
% BARR_1981 Evaluate barr_1981.
%   value = ricemath.fluidfriction.barr_1981(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('barr_1981', re, ed);
end
