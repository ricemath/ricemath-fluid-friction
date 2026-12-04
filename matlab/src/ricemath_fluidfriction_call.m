function result = ricemath_fluidfriction_call(name, varargin)
    % RICEMATH_FLUIDFRICTION_CALL Broadcast real arrays and call the C gateway.
    % Copyright (c) 2026 Kevin J. Rice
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
    result = ricemath_fluidfriction_mex(name, varargin{:});
end
