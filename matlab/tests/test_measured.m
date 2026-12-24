function test_measured()
    % TEST_MEASURED Measured struct inputs: reference, plain match, errors, and warnings.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the reference table, when scalar structs run, then value, std_dev and gradient agree.
%! lines = strsplit(fileread('tests/data/uncertain_reference.tsv'), "\n");
%! known = ricemath.fluidfriction.functions();
%! checked = 0;
%! for index = 3:numel(lines)
%!   cells = strsplit(lines{index}, "\t");
%!   if numel(cells) ~= 6 || ~any(strcmp(cells{1}, known)) || any(strcmp(cells(2:3), '-'))
%!     continue
%!   end
%!   x = str2double(cells(2:3)); want = str2double(cells(4:6));
%!   deviation = [0.001 * x(1), 0.002 * x(2)];
%!   call = str2func(['ricemath.fluidfriction.' cells{1}]);
%!   result = call(struct('value', x(1), 'std_dev', deviation(1)), ...
%!                 struct('value', x(2), 'std_dev', deviation(2)));
%!   plain = call(x(1), x(2));
%!   assert(typecast(result.value, 'uint64'), typecast(plain, 'uint64'));
%!   assert(result.gradient, want(2:3), -1e-6);
%!   assert(result.std_dev, sqrt(sum((want(2:3) .* deviation) .^ 2)), -1e-6);
%!   exact = call(x(1), x(2) + 0);
%!   zero = call(struct('value', x(1), 'std_dev', 0), x(2));
%!   assert(zero.std_dev, 0);
%!   assert(zero.gradient, want(2:3), -1e-6);
%!   checked = checked + 1;
%! end
%! assert(checked >= 10);

%!test
%! % Given bad structs, when called, then each is rejected and std_dev is named.
%! f = @ricemath.fluidfriction.colebrook;
%! bad = {-1, Inf, NaN};
%! for index = 1:3
%!   try
%!     f(struct('value', 1e5, 'std_dev', bad{index}), 1e-3); error('no error');
%!   catch err
%!     assert(~isempty(strfind(err.message, 'std_dev')));
%!   end
%! end
%! pair = [struct("value", 1e5, "std_dev", 1), struct("value", 1e5, "std_dev", 1)];
%! try
%!   f(pair, 1e-3); error("no error");
%! catch err
%!   assert(~isempty(strfind(err.message, "struct array")));
%! end

%!error <invalid_input> ricemath.fluidfriction.colebrook(struct('value', -5, 'std_dev', 1), 1e-3)
%!error <struct array> ricemath.fluidfriction.colebrook(repmat(struct('value', 1, ...
%!                                                              'std_dev', 0), 1, 2), 1)

%!test
%! % Given a range edge, when two deviations leave the range, then near_limit warns.
%! lastwarn('');
%! result = ricemath.fluidfriction.colebrook(struct('value', 100, 'std_dev', 60), 1e-3);
%! [~, identifier] = lastwarn();
%! assert(isfinite(result.value));
%! assert(identifier, 'ricemath:fluidfriction:near_limit');
