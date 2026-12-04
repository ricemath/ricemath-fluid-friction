function failures = run_tests()
    % RUN_TESTS Run the Octave test blocks and return the number of failures.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        fprintf('%s: %d/%d passed\n', files(index).name, passed, total);
        failures = failures + total - passed + (total == 0);
    end
end
