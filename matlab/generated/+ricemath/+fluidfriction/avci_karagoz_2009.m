function value = avci_karagoz_2009(re, ed)
% AVCI_KARAGOZ_2009 Evaluate avci_karagoz_2009.
%   value = ricemath.fluidfriction.avci_karagoz_2009(re, ed)
%   re: Reynolds number (unitless).
%   ed: relative roughness (unitless).
%   Real arrays broadcast; single inputs produce single outputs.
%   Output: Darcy friction factor (unitless).
%   Errors: ricemath:fluidfriction:<C status name>; invalid_input for bad arrays.
% Copyright (c) 2026 Kevin J. Rice
    value = ricemath_fluidfriction_call('avci_karagoz_2009', re, ed);
end
