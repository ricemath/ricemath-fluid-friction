function test_part1()
    % TEST_PART1 Gateway generation, shape, precision, and error contracts.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given generated files, when edited or stale, then --check fails with a diff.
%! root = tempname();
%! mkdir(fullfile(root, 'tools', 'matlab'));
%! cleanup = onCleanup(@() rmdir(root, 's'));
%! mkdir(fullfile(root, 'capi', 'include'));
%! copyfile('tools/matlab/gen_mex.py', fullfile(root, 'tools', 'matlab'));
%! copyfile('capi/include/ricemath_fluid_friction.h', fullfile(root, 'capi', 'include'));
%! copyfile('capi/include/ricemath_fluid_friction_uncertain.h', ...
%!          fullfile(root, 'capi', 'include'));
%! command = sprintf('python3 -I "%s"', fullfile(root, 'tools', 'matlab', 'gen_mex.py'));
%! [status, output] = system(command);
%! assert(status, 0);
%! [status, output] = system([command ' --check']);
%! assert(status, 0);
%! path = fullfile(root, 'matlab', 'generated', 'miss_hit.cfg');
%! file = fopen(path, 'a'); fprintf(file, '# drift\n'); fclose(file);
%! [status, output] = system([command ' --check']);
%! assert(status, 1); assert(~isempty(strfind(output, '-# drift')));
%! [status, output] = system(command);
%! assert(status, 0);
%! fclose(fopen(fullfile(root, 'matlab', 'generated', 'stale.m'), 'w'));
%! [status, output] = system([command ' --check']);
%! assert(status, 1); assert(~isempty(strfind(output, 'stale.m')));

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
%! % Given malformed commands, when dispatched, then reject the whole name.
%! for args = {{char(['laminar'; 'version']), 1e5}, ...
%!             {['laminar' char(0) 'extra'], 1e5}, {'laminar'}, {'unknown', 1e5}}
%!     try
%!         ricemath_fluidfriction_mex(args{1}{:});
%!         error('test:missing', 'Expected invalid_input');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:fluidfriction:invalid_input');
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

%!test
%! result = ricemath.fluidfriction.friction_factor_with(2, single([1e4, 1e5]), 0.001);
%! assert(isa(result, 'single'));
%! assert(result, ricemath.fluidfriction.clamond(single([1e4, 1e5]), single(0.001)));
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(ricemath.fluidfriction.functions(), strsplit(strtrim(names), '\n'));

%!test
%! for args = {{'laminar', 1 + 1i}, {'laminar', sparse(1)}, ...
%!             {'haaland', ones(2), ones(3)}, {'friction_factor_with', NaN, 1e5, 0}}
%!     try
%!         ricemath_fluidfriction_call(args{1}{:});
%!         error('test:missing', 'Expected invalid_input');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:fluidfriction:invalid_input');
%!     end
%! end

%!test
%! % Given C header methods, when metadata is queried, then each identifier has the header name.
%! header = fileread('capi/include/ricemath_fluid_friction.h');
%! names = regexp(header, '#define RM_FRICTION_METHOD_([A-Z0-9_]+) [0-9]+', 'tokens');
%! names = names(1:end - 1); % The last macro is METHOD_COUNT.
%! [count, err] = ricemath.fluidfriction.method_count();
%! assert(isempty(err));
%! assert(count, numel(names));
%! for index = 1:count
%!     [name, err] = ricemath.fluidfriction.method_name(index - 1);
%!     assert(isempty(err));
%!     assert(name, lower(names{index}{1}));
%! end
%! for bad = {-1, count, NaN, Inf, 0.5, [0, 1], complex(0, 1), '0'}
%!     try
%!         ricemath.fluidfriction.method_name(bad{1});
%!         error('test:missing', 'Expected invalid_input');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:fluidfriction:invalid_input');
%!     end
%! end
