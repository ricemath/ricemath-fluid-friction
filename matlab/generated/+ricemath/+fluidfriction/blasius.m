function value = blasius(re)
% BLASIUS Evaluate blasius.
%   value = ricemath.fluidfriction.blasius(re)
%   re: Reynolds number (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('blasius', re);
end
