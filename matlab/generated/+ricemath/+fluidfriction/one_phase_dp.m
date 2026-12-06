function [result, err] = one_phase_dp(m, rho, mu, d, roughness, l)
% ONE_PHASE_DP Compute pressure drop (Pa).
%   result = ricemath.fluidfriction.one_phase_dp(m, rho, mu, d, roughness, l)
%   m: mass flow (kg/s); real array.
%   rho: density (kg/m^3); real array.
%   mu: viscosity (Pa s); real array.
%   d: diameter (m); real array.
%   roughness: roughness (m); real array.
%   l: length (m); real array.
%   Output: broadcast input shape; single if any input is single.
%   [result, err] returns [] and error details on a C error; err is [] on success.
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_fluidfriction_call('one_phase_dp', m, rho, mu, d, roughness, l);
    else
        [result, err] = ricemath_fluidfriction_call('one_phase_dp', m, rho, mu, d, roughness, l);
    end
end
