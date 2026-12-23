function [result, err] = laminar_transition_pipe()
% LAMINAR_TRANSITION_PIPE Return the Reynolds number below which pipe flow is laminar.
%   result = ricemath.fluidfriction.laminar_transition_pipe()
%   Inputs: none. Output: Reynolds number (unitless), the double 2040.
%   Errors: gateway loading errors.
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_fluidfriction_mex('laminar_transition_pipe');
end
