function [result, err] = ricemath_fluidfriction_call(name, varargin)
    % RICEMATH_FLUIDFRICTION_CALL Broadcast real arrays and call the C gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if any(cellfun(@isstruct, varargin))
        % Measured inputs: the gateway checks each struct and calls the shared C routine.
        [result, err] = ricemath_fluidfriction_mex(name, varargin{:});
        return
    end
    shape = 0;
    precision = 'double';
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
            error('ricemath:fluidfriction:invalid_input', 'Inputs must be full real float arrays');
        end
        if isa(value, 'single')
            precision = 'single';
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:fluidfriction:invalid_input', 'Incompatible broadcast dimensions');
        end
    end
    for index = 1:numel(varargin)
        varargin{index} = cast(bsxfun(@plus, varargin{index}, shape), precision);
    end
    [result, err] = ricemath_fluidfriction_mex(name, varargin{:});
    if isempty(err)
        return
    end
    err = describe_error(name, varargin, err);
    if nargout < 2
        error(['ricemath:fluidfriction:' err.kind_name], '%s', err.message);
    end
end

function err = describe_error(name, args, err)
    for index = 1:numel(args)
        args{index} = args{index}(err.index);
    end
    err = rmfield(err, 'index');
    % The C status identifies the input; recover its domain reason from the call.
    if strcmp(err.kind_name, 'invalid_input')
        if ~isfield(err, 'name')
            % one_phase_dp can reject derived Re or relative roughness.
            err.name = 're';
            velocity = args{1} / (cast(pi / 4, class(args{1})) * args{4} * ...
                                  args{4} * args{2});
            reynolds = args{2} * velocity * args{4} / args{3};
            if isfinite(reynolds) && reynolds > 0
                err.name = 'ed';
            end
        end
        if any(strcmp(err.name, {'ed', 'roughness', 'v', 'aspect_ratio', ...
                                 'radius_ratio', 'inner_radius'}))
            err.reason = 'must be finite and at least 0';
        else
            err.reason = 'must be finite and greater than 0';
        end
        err = describe_duct_error(args, err);
        err.message = ['invalid input ' err.name ': ' err.reason];
    elseif strcmp(err.kind_name, 'no_value')
        err.reason = 'the formula gives no positive finite value for these inputs';
        if strcmp(name, 'friction_factor_with') && args{1}(1) == 1
            args = args(2:3);
            name = 'colebrook';
        end
        if strcmp(name, 'colebrook')
            product = cast(log(10) / 18.574, class(args{1})) .* args{2} .* args{1};
            if any(~isfinite(product(:)))
                err.reason = 'ed * re overflows';
            elseif any(args{2}(:) >= 3.7)
                err.reason = 'the Colebrook equation has no solution (ed >= 3.7)';
            end
        end
        err.message = ['no value: ' err.reason];
    else
        err.message = err.kind_name;
    end
end

function err = describe_duct_error(args, err)
    if ~isfinite(args{1}) || args{1} < 0
        return
    end
    switch err.name
        case {'aspect_ratio', 'radius_ratio'}
            err.reason = 'must be at most 1 for a rectangle, and less than 1 for an annulus';
        case 'inner_radius'
            err.reason = 'must be less than outer_radius';
    end
end
