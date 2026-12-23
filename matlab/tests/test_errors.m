function test_errors()
    % TEST_ERRORS Both public output forms retain core error details.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid inputs, when called with two outputs, then return details without throwing.
%! for precision = {'double', 'single'}
%!     bad = cast(-1, precision{1});
%!     [result, err] = ricemath.fluidfriction.laminar(bad);
%!     assert(isempty(result));
%!     assert(err.status, 257);
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.name, 're');
%!     assert(err.reason, 'must be finite and greater than 0');
%!     assert(err.message, ['invalid input re: ' err.reason]);
%!     try
%!         result = ricemath.fluidfriction.laminar(bad);
%!         error('test:missing', 'Expected invalid_input');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:fluidfriction:invalid_input');
%!         assert(~isempty(strfind(exception.message, err.message)));
%!     end
%! end

%!test
%! % Given no-value inputs, when either output form runs, then retain the Rust reason.
%! [result, err] = ricemath.fluidfriction.colebrook(1e5, 4);
%! assert(isempty(result));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(err.reason, 'the Colebrook equation has no solution (ed >= 3.7)');
%! assert(~isfield(err, 'name'));
%! try
%!     result = ricemath.fluidfriction.colebrook(1e5, 4);
%!     error('test:missing', 'Expected no_value');
%! catch exception
%!     assert(exception.identifier, 'ricemath:fluidfriction:no_value');
%!     assert(~isempty(strfind(exception.message, err.message)));
%! end

%!test
%! [result, err] = ricemath.fluidfriction.laminar([1e4, 1e5]);
%! assert(isempty(err));
%! assert(result, ricemath.fluidfriction.laminar([1e4, 1e5]));
%! [result, err] = ricemath.fluidfriction.laminar([1e4, -1]);
%! assert(isempty(result));
%! assert(err.name, 're');
%! [result, err] = ricemath.fluidfriction.friction_factor_with(99, 1e5, 0);
%! assert(isempty(result));
%! assert(err.kind_name, 'unknown_method');

%!test
%! % Given nonfinite and nonnegative-domain errors, both forms expose the same detail.
%! for bad = {NaN, Inf, -0.001}
%!     [result, err] = ricemath.fluidfriction.haaland(1e5, bad{1});
%!     assert(isempty(result));
%!     assert(err.status, 513);
%!     assert(err.name, 'ed');
%!     assert(err.reason, 'must be finite and at least 0');
%!     try
%!         result = ricemath.fluidfriction.haaland(1e5, bad{1});
%!         error('test:missing', 'Expected invalid_input');
%!     catch exception
%!         assert(exception.identifier, 'ricemath:fluidfriction:invalid_input');
%!         assert(~isempty(strfind(exception.message, err.message)));
%!     end
%! end
%! [result, err] = ricemath.fluidfriction.colebrook([1e5, realmax], [4, realmax]);
%! assert(err.reason, 'the Colebrook equation has no solution (ed >= 3.7)');

%!test
%! % Given derived input overflow, the unencoded status still retains the Rust name.
%! [result, err] = ricemath.fluidfriction.one_phase_dp(realmax, 1, 1, 1, 0, 1);
%! assert(isempty(result));
%! assert(err.status, 1);
%! assert(err.name, 're');
%! [result, err] = ricemath.fluidfriction.one_phase_dp(1, 1000, 0.001, 0.1, realmax, 1);
%! assert(err.status, 1);
%! assert(err.name, 'ed');
%! [result, err] = ricemath.fluidfriction.rao_kumar_2007(1e5, 0);
%! assert(err.reason, 'the formula gives no positive finite value for these inputs');
%! try
%!     result = ricemath.fluidfriction.rao_kumar_2007(1e5, 0);
%!     error('test:missing', 'Expected no_value');
%! catch exception
%!     assert(exception.identifier, 'ricemath:fluidfriction:no_value');
%!     assert(~isempty(strfind(exception.message, err.message)));
%! end

%!test
%! [version, err] = ricemath.fluidfriction.version();
%! assert(ischar(version));
%! assert(isempty(err));
%! [names, err] = ricemath.fluidfriction.functions();
%! assert(iscell(names));
%! assert(isempty(err));

%!test
%! % Given no inputs, when the transition is read, then it is the C constant 2040 as a double.
%! [value, err] = ricemath.fluidfriction.laminar_transition_pipe();
%! assert(value, 2040);
%! assert(isa(value, 'double'));
%! assert(isempty(err));
%! % Given an input, when the function is called, then Octave rejects the call.
%! assert(ricemath.fluidfriction.laminar_transition_pipe(), 2040);
%! try
%!     ricemath.fluidfriction.laminar_transition_pipe(1);
%!     error('test:missing', 'Expected an error');
%! catch exception
%!     assert(~strcmp(exception.identifier, 'test:missing'));
%! end
