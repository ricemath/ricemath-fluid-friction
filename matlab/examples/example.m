% Darcy friction and pressure drop through the native library.
% Copyright (c) 2026 Kevin J. Rice
fprintf('Laminar: %.12g\n', ricemath.fluidfriction.laminar(1000));
fprintf('Colebrook: %.12g\n', ricemath.fluidfriction.colebrook(1e5, 1e-4));
fprintf('Haaland single: %.12g\n', ricemath.fluidfriction.haaland(single(1e5), single(1e-4)));
fprintf('Default: %.12g\n', ricemath.fluidfriction.friction_factor(1e5, 1e-4));
fprintf('Pressure drop (Pa): %.12g\n', ...
        ricemath.fluidfriction.one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1));
[value, err] = ricemath.fluidfriction.laminar(-1);
fprintf('Error: %s, %s: %s\n', err.kind_name, err.name, err.reason);
