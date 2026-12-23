function [result, err] = annular_hydraulic_diameter(inner_radius, outer_radius)
% ANNULAR_HYDRAULIC_DIAMETER Compute hydraulic diameter (m).
%   result = ricemath.fluidfriction.annular_hydraulic_diameter(inner_radius, outer_radius)
%   inner_radius: inner radius (m); real array.
%   outer_radius: outer radius (m); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('annular_hydraulic_diameter', inner_radius, outer_radius);
    else
        [result, err] = ricemath_fluidfriction_call('annular_hydraulic_diameter', inner_radius, outer_radius);
    end
end
