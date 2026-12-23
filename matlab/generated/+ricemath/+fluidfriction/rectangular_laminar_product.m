function [result, err] = rectangular_laminar_product(aspect_ratio)
% RECTANGULAR_LAMINAR_PRODUCT Compute Darcy factor times Reynolds number (unitless).
%   result = ricemath.fluidfriction.rectangular_laminar_product(aspect_ratio)
%   aspect_ratio: shorter/longer side ratio (unitless); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('rectangular_laminar_product', aspect_ratio);
    else
        [result, err] = ricemath_fluidfriction_call('rectangular_laminar_product', aspect_ratio);
    end
end
