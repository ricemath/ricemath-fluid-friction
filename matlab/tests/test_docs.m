function test_docs(document)
    % TEST_DOCS Check the published script, its output, and API coverage.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    script = fullfile(pwd(), 'matlab', 'examples', 'example.m');
    code = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, fileread(script)), code)), ...
           'Document MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    start = strfind(document, marker);
    assert(numel(start), 1);
    tail = document(start:end);
    block = regexp(tail, '```text\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(block), 'Expected output block is missing');
    actual = strsplit(evalc('eval(fileread(script))'), '\n');
    expected = strsplit(block{1}, '\n');
    line = numel(strfind(document(1:start), sprintf('\n'))) + 3;
    assert(numel(actual), numel(expected), 'Document output line count differs');
    for index = 1:numel(expected)
        assert(strcmp(actual{index}, expected{index}), ...
               sprintf('docs/matlab.md line %d: expected "%s", got "%s"', ...
                       line + index - 1, expected{index}, actual{index}));
    end
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names), '\n')
        assert(~isempty(strfind(document, ['`rm_friction_' name{1} '`'])), ...
               ['Missing API row: ' name{1}]);
    end
end

%!test
%! % Given the guide, when the example runs, then code, output and API names agree.
%! test_docs();

%!test
%! % Given a changed output line, when checked, then the failure names its document line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! offset = strfind(document(start:end), sprintf('```text\n'));
%! position = start + offset(1) + numel(sprintf('```text\n')) - 1;
%! document(position) = '#';
%! try
%!     test_docs(document);
%!     error('test:missing', 'Expected documentation mismatch');
%! catch exception
%!     assert(~isempty(strfind(exception.message, 'docs/matlab.md line ')));
%! end

%!test
%! % Given the duct example, when run, then its output matches the user page.
%! document = fileread('docs/matlab.md');
%! section = strsplit(document, '### Laminar ducts');
%! block = regexp(section{2}, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
%! expected = regexp(section{2}, '```text\n([\s\S]*?)```', 'tokens', 'once');
%! assert(strcmp(evalc(block{1}), expected{1}));
