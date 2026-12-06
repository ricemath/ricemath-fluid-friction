function [result, err] = functions()
% FUNCTIONS Return library functions.
%   result = ricemath.fluidfriction.functions()
%   Inputs: none. Output: version text or cell array of function names.
%   Errors: gateway loading errors.
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_fluidfriction_mex('functions');
end
