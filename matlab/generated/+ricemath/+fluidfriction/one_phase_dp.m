function value = one_phase_dp(m, rho, mu, d, roughness, l)
% ONE_PHASE_DP Evaluate one_phase_dp.
%   value = ricemath.fluidfriction.one_phase_dp(m, rho, mu, d, roughness, l)
%   m: mass flow (kg/s).
%   rho: density (kg/m^3).
%   mu: dynamic viscosity (Pa s).
%   d: diameter (m).
%   roughness: roughness (m).
%   l: length (m).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: pressure drop (Pa).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('one_phase_dp', m, rho, mu, d, roughness, l);
end
