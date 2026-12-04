function test_part1()
    % TEST_PART1 Check the generated MATLAB binding contract.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(strcmp(ricemath.fluidfriction.version(), ...
%!     regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once'){1}));
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names))
%!     assert(exist(fullfile('matlab/generated/+ricemath/+fluidfriction', ...
%!                          [name{1} '.m']), 'file'), 2);
%! end

%!test
%! value = ricemath.fluidfriction.laminar([100; 200]);
%! assert(size(value), [2, 1]);
%! assert(value, [0.64; 0.32]);
%! value = ricemath.fluidfriction.clamond([1e4; 1e5], [0, 0.001, 0.01]);
%! assert(size(value), [2, 3]);
%! assert(value(2, 3), ricemath.fluidfriction.clamond(1e5, 0.01));
%! assert(isa(ricemath.fluidfriction.laminar(single(100)), 'single'));
%! try
%!     ricemath.fluidfriction.laminar(-1);
%!     error('test:missing', 'Expected invalid input');
%! catch err
%!     assert(err.identifier, 'ricemath:fluidfriction:invalid_input');
%! end
