function test_part1()
    % TEST_PART1 Gateway generation, shape, precision, and error contracts.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one native Rust fixture_results run supplied by the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_FLUID_FRICTION_RESULTS')), '\n');
%! for name = {'laminar', 'haaland', 'fang_2011'}
%!     for precision = {'f64', 'f32'}
%!         prefix = sprintf('F\t%s\t%s\t', precision{1}, name{1});
%!         row = rows{find(strncmp(rows, prefix, numel(prefix)), 1)};
%!         fields = strsplit(row, '\t');
%!         if strcmp(precision{1}, 'f32')
%!             kind = 'single'; integer = 'uint32';
%!         else
%!             kind = 'double'; integer = 'uint64';
%!         end
%!         decode = @(s) typecast(bitor(bitshift(uint64(hex2dec(s(1:8))), 32), ...
%!                                    uint64(hex2dec(s(9:16)))), kind);
%!         if strcmp(kind, 'single')
%!             decode = @(s) typecast(uint32(hex2dec(s)), kind);
%!         end
%!         args = {decode(fields{4})};
%!         if ~strcmp(fields{5}, '-'), args{2} = decode(fields{5}); end
%!         actual = feval(['ricemath.fluidfriction.' name{1}], args{:});
%!         assert(isa(actual, kind));
%!         assert(typecast(actual, integer), typecast(decode(fields{7}), integer));
%!     end
%! end

%!test
%! actual = ricemath.fluidfriction.haaland([1e4; 1e5], [0, 0.001, 0.01]);
%! assert(size(actual), [2, 3]);
%! assert(actual(2, 3), ricemath.fluidfriction.haaland(1e5, 0.01));
%! assert(size(ricemath.fluidfriction.laminar(zeros(0, 3))), [0, 3]);

%!test
%! try
%!     ricemath.fluidfriction.laminar(-1);
%!     error('test:missing', 'Expected invalid_input');
%! catch exception
%!     assert(exception.identifier, 'ricemath:fluidfriction:invalid_input');
%! end

%!test
%! version = regexp(fileread('Cargo.toml'), 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.fluidfriction.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names), '\n')
%!     assert(exist(fullfile('matlab/generated/+ricemath/+fluidfriction', ...
%!                           [name{1} '.m']), 'file'), 2);
%! end
