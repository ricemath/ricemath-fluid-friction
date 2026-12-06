function [result, err] = version()
% VERSION Return library version.
%   result = ricemath.fluidfriction.version()
%   Inputs: none. Output: version text or cell array of function names.
%   Errors: gateway loading errors.
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_fluidfriction_mex('version');
end
