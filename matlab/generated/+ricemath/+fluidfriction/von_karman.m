function [result, err] = von_karman(ed)
% VON_KARMAN Compute Darcy factor (unitless).
%   result = ricemath.fluidfriction.von_karman(ed)
%   ed: relative roughness (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('von_karman', ed);
    else
        [result, err] = ricemath_fluidfriction_call('von_karman', ed);
    end
end
