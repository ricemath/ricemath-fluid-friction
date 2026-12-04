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

%!function value = from_bits(bits, precision)
%! if strcmp(precision, 'f32')
%!     value = typecast(uint32(hex2dec(bits)), 'single');
%! else
%!     word = bitor(bitshift(uint64(hex2dec(bits(1:8))), 32), uint64(hex2dec(bits(9:16))));
%!     value = typecast(word, 'double');
%! end
%!endfunction

%!test
%! % Expected bits come from one native Rust fixture_results run in the gate.
%! results = fileread(getenv('RICEMATH_FLUID_FRICTION_RESULTS'));
%! for precision = {'f64', 'f32'}
%!     for name = {'laminar', 'clamond', 'haaland'}
%!         row = regexp(results, ['(?m)^F\t', precision{1}, '\t', name{1}, ...
%!             '\t([0-9a-f]+)\t([0-9a-f-]+)\t0\t([0-9a-f]+)$'], 'tokens', 'once');
%!         assert(~isempty(row));
%!         args = {from_bits(row{1}, precision{1})};
%!         if ~strcmp(row{2}, '-')
%!             args{2} = from_bits(row{2}, precision{1});
%!         end
%!         actual = feval(['ricemath.fluidfriction.', name{1}], args{:});
%!         expected = from_bits(row{3}, precision{1});
%!         assert(strcmp(class(actual), class(expected)));
%!         assert(isequal(typecast(actual, 'uint8'), typecast(expected, 'uint8')));
%!     end
%! end

%!test
%! assert(size(ricemath.fluidfriction.clamond(zeros(0, 2), 0)), [0, 2]);
%! assert(size(ricemath.fluidfriction.clamond(ones(2, 1, 3) * 1e5, [0, .01])), [2, 2, 3]);
%! assert(ricemath.fluidfriction.friction_factor_with(0, 100, 0), ...
%!        ricemath.fluidfriction.laminar(100));
%! invalid = {{'laminar', sparse(1)}, {'laminar', 1i}, {'laminar'}, ...
%!            {'laminar', [1, 2], 0}, {'friction_factor_with', NaN, 1e5, 0}};
%! for args = invalid
%!     try
%!         ricemath_fluidfriction_mex(args{1}{:});
%!         error('test:missing', 'Expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:fluidfriction:invalid_input');
%!     end
%! end
