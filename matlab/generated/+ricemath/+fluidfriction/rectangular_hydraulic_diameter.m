function [result, err] = rectangular_hydraulic_diameter(width, height)
% RECTANGULAR_HYDRAULIC_DIAMETER Compute hydraulic diameter (m).
%   result = ricemath.fluidfriction.rectangular_hydraulic_diameter(width, height)
%   width: width (m); real array.
%   height: height (m); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('rectangular_hydraulic_diameter', width, height);
    else
        [result, err] = ricemath_fluidfriction_call('rectangular_hydraulic_diameter', width, height);
    end
end
