function value = ricemath_fluidfriction_call(name, varargin)
    % RICEMATH_FLUIDFRICTION_CALL Broadcast real floating arrays through the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    precision = 'double';
    for index = 1:numel(varargin)
        arg = varargin{index};
        if ~isnumeric(arg) || ~isreal(arg) || issparse(arg)
            error('ricemath:fluidfriction:invalid_input', 'Inputs must be full real arrays.');
        end
        if isa(arg, 'single')
            precision = 'single';
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(arg)));
        catch
            error('ricemath:fluidfriction:invalid_input', 'Input shapes do not broadcast.');
        end
    end
    for index = 1:numel(varargin)
        varargin{index} = cast(bsxfun(@plus, varargin{index}, shape), precision);
    end
    value = ricemath_fluidfriction_mex(name, varargin{:});
end
