function test_replay()
    % TEST_REPLAY Replay native result bits and every populated Rust error field.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FLUID_FRICTION_RESULTS');
    assert(~isempty(path), 'RICEMATH_FLUID_FRICTION_RESULTS must name native results');
    original = strtrim(fileread(path));
    if strncmp(original, sprintf('R\t'), 2)
        output = original;
    else
        % Detail mode adds fields without changing the stream used by other bindings.
        command = 'nice -n 10 target/debug/examples/fixture_results --details --ducts';
        [status, output] = system(command);
        assert(status, 0, 'Native error-detail producer failed');
        plain = regexprep(strtrim(output), ...
                          '(?m)^R\t([^\n]*)\t[^\t\n]*\t[^\t\n]*\t[^\t\n]*$', '$1');
        assert(strcmp(plain, original), 'Detail and value streams differ');
    end
    rows = strsplit(strtrim(output), '\n');
    names = ricemath.fluidfriction.functions();
    seen = false(2, numel(names));
    groups = repmat({cell(0, 3)}, 2, numel(names));
    differences = {};
    counts = [0, 0];
    errors = 0;
    for line = 1:numel(rows) - 1
        fields = strsplit(rows{line}, '\t');
        name = fields{4};
        try
            if ~strcmp(fields{1}, 'R')
                error('Expected R row');
            end
            [name, args, precision] = replay_args(fields(2:end - 3));
            counts(precision) = counts(precision) + 1;
            binding = find(strcmp(names, name));
            seen(precision, binding) = true;
            if strcmp(fields{end - 4}, '0')
                if ~all(strcmp(fields(end - 2:end), '-'))
                    error('Success row has error fields');
                end
                groups{precision, binding}(end + 1, :) = {args, fields{end - 3}, line};
            else
                [value, err] = feval(['ricemath.fluidfriction.' name], args{:});
                compare_result(value, err, fields);
                errors = errors + ~isempty(err);
            end
        catch exception
            differences{end + 1} = sprintf('line %d, %s: %s', line, name, exception.message);
        end
    end
    differences = [differences, replay_success(groups, names)];
    ending = strsplit(rows{end}, '\t');
    assert(ending{1}, 'END');
    assert(~isempty(regexp(original, ['END\t' ending{2} '$'], 'once')));
    assert(sum(counts), str2double(ending{2}), 'END count differs');
    assert(all(seen(:)), 'Every bound function must have a line in each precision');
    fprintf('MATLAB replay: %d f64, %d f32, %d total, %d errors, %d differences\n', ...
            counts(1), counts(2), sum(counts), errors, numel(differences));
    for index = 1:min(10, numel(differences))
        fprintf('%s\n', differences{index});
    end
    assert(isempty(differences), 'Fixture replay differs');
end

function [name, args, precision] = replay_args(fields)
    precision = 1 + strcmp(fields{2}, 'f32');
    switch fields{1}
        case 'P'
            name = 'one_phase_dp';
            inputs = fields(3:end - 2);
        case 'Q'
            name = 'darcy_weisbach';
            inputs = fields(3:end - 2);
        otherwise
            name = fields{3};
            inputs = fields(4:end - 2);
    end
    inputs = inputs(~strcmp(inputs, '-'));
    args = cellfun(@(s) decode(s, precision), inputs, 'UniformOutput', false);
    if strcmp(fields{1}, 'W')
        methods = {'laminar', 'colebrook', 'clamond', 'blasius', ...
                   'prandtl_von_karman_nikuradse', 'von_karman', 'moody', 'alshul_1952', ...
                   'wood_1966', 'churchill_1973', 'eck_1973', 'jain_1976', ...
                   'swamee_jain_1976', 'churchill_1977', 'chen_1979', 'round_1980', ...
                   'shacham_1980', 'barr_1981', 'zigrang_sylvester_1', ...
                   'zigrang_sylvester_2', 'haaland', 'serghides_1', 'serghides_2', ...
                   'tsal_1989', 'manadilli_1997', 'romeo_2002', 'sonnad_goudar_2006', ...
                   'rao_kumar_2007', 'buzzelli_2008', 'avci_karagoz_2009', ...
                   'papaevangelo_2010', 'brkic_2011_1', 'brkic_2011_2', 'fang_2011'};
        args = [{find(strcmp(methods, name)) - 1}, args];
        name = 'friction_factor_with';
    end
end

function differences = replay_success(groups, names)
    % Batch successful rows through the public broadcast interface; retain each row's bits.
    differences = {};
    for precision = 1:2
        for binding = 1:numel(names)
            records = groups{precision, binding};
            if isempty(records)
                continue
            end
            args = cell(size(records{1, 1}));
            for index = 1:numel(args)
                args{index} = cellfun(@(row) row{index}, records(:, 1));
            end
            [values, err] = feval(['ricemath.fluidfriction.' names{binding}], args{:});
            if isempty(err)
                equal = strcmp(cellstr(num2hex(values(:))), records(:, 2));
            else
                equal = false(size(records, 1), 1);
            end
            for row = find(~equal).'
                differences{end + 1} = sprintf('line %d, %s: status or result bits differ', ...
                                               records{row, 3}, names{binding});
            end
        end
    end
end

function value = decode(bits, precision)
    if strcmp(bits, '-')
        error('Absent field cannot be decoded as bits');
    end
    kinds = {'double', 'single'};
    value = hex2num(bits, kinds{precision});
end

function compare_result(value, err, fields)
    status = str2double(fields{end - 4});
    assert(fields{end - 3}, '-', 'Error value must be absent');
    assert(isempty(value));
    assert(err.status, status, 'Status differs');
    kinds = {'invalid_input', 'no_value'};
    assert(err.kind_name, kinds{mod(status, 256)});
    expected = {'status', 'kind_name', 'message', 'reason'};
    if ~strcmp(fields{end - 2}, '-')
        assert(err.name, fields{end - 2});
        expected{end + 1} = 'name';
    end
    assert(sort(fieldnames(err)), sort(expected(:)));
    assert(err.reason, fields{end - 1});
    assert(err.message, fields{end});
end

%!test
%! % Given native fixtures, when replayed, then status, bits and all details equal Rust.
%! test_replay();

%!test
%! % Given the variable unset, when replay runs, then the failure names the variable.
%! previous = getenv('RICEMATH_FLUID_FRICTION_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_FLUID_FRICTION_RESULTS', previous));
%! setenv('RICEMATH_FLUID_FRICTION_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing', 'Expected missing results failure');
%! catch exception
%!     assert(~isempty(strfind(exception.message, 'RICEMATH_FLUID_FRICTION_RESULTS')));
%! end
