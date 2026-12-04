function value = sonnad_goudar_2006(re, ed)
% SONNAD_GOUDAR_2006 Evaluate sonnad_goudar_2006.
%   value = ricemath.fluidfriction.sonnad_goudar_2006(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('sonnad_goudar_2006', re, ed);
end
