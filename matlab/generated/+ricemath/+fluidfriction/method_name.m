function [result, err] = method_name(method)
% METHOD_NAME Return the method name text.
%   Method identifiers are zero-based scalar integers.
%   Errors: invalid_input for an unknown or malformed method.
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_fluidfriction_mex('method_name', method);
end
