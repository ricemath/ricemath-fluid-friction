function [result, err] = method_count()
% METHOD_COUNT Return the number of friction methods.
%   Method identifiers are zero-based scalar integers.
%   Errors: invalid_input for an unknown or malformed method.
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_fluidfriction_mex('method_count');
end
