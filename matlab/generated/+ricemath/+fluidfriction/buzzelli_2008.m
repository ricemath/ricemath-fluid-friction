function value = buzzelli_2008(re, ed)
% BUZZELLI_2008 Evaluate buzzelli_2008.
%   value = ricemath.fluidfriction.buzzelli_2008(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('buzzelli_2008', re, ed);
end
