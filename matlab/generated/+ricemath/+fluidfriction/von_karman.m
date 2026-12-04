function result = von_karman(ed)
% VON_KARMAN Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.von_karman(ed)
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidfriction_call('von_karman', ed);
end
