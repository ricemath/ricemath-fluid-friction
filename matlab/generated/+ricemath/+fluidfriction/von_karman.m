function value = von_karman(ed)
% VON_KARMAN Evaluate von_karman.
%   value = ricemath.fluidfriction.von_karman(ed)
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('von_karman', ed);
end
