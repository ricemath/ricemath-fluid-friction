function test_pkg(root)
    % TEST_PKG Install and exercise an isolated binary Octave package.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        root = tempname();
        mkdir(root);
        cleanup = onCleanup(@() rmdir(root, 's'));
        command = sprintf(['XDG_CONFIG_HOME="%s" octave --no-gui --no-window-system ' ...
                           '--norc --quiet --eval "' ...
                           'addpath(fullfile(pwd(), ''matlab'', ''tests'')); ' ...
                           'test_pkg(''%s'')"'], ...
                          root, root);
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
            fullfile(pwd(), 'target', 'matlab'), fullfile(pwd(), 'matlab', 'tests'));
    cleanup = onCleanup(@() uninstall_package());
    addpath(fullfile(pwd(), 'matlab', 'pkg'));
    archive = build_pkg(fullfile(root, 'build'), which('ricemath_fluidfriction_mex'));
    assert(exist(archive, 'file'), 2);
    files = dir(fullfile(root, 'build'));
    [folder, name, extension] = fileparts(archive);
    assert({files(~[files.isdir]).name}, {[name extension]});
    assert(sum([files.isdir]), 2, 'Staging directories were not removed');
    forbidden = fullfile(pwd(), 'matlab', 'pkg', 'must_not_be_created');
    try
        build_pkg(forbidden, which('ricemath_fluidfriction_mex'));
        error('test:missing', 'Expected source-tree output rejection');
    catch exception
        assert(exception.identifier, 'ricemath:package:output');
    end
    assert(exist(forbidden, 'dir'), 0, 'Builder wrote into the source tree');
    pkg('prefix', fullfile(root, 'installed'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
           fullfile(pwd(), 'target', 'matlab'));
    clear ricemath_fluidfriction_call ricemath_fluidfriction_mex;
    pkg('load', 'ricemath-fluidfriction');
    assert(strncmp(which('ricemath_fluidfriction_mex'), root, numel(root)));
    assert(strncmp(which('ricemath_fluidfriction_call'), root, numel(root)));
    assert(strncmp(which('ricemath.fluidfriction.laminar'), root, numel(root)));
    assert(ricemath.fluidfriction.laminar(1000), 64 / 1000);
    assert(isa(ricemath.fluidfriction.laminar(single(1000)), 'single'));
    installed = pkg('list');
    assert(numel(installed), 1);
    directory = installed{1}.dir;
    assert(exist(fullfile(directory, 'doc', 'LICENSE-MIT'), 'file'), 2);
    assert(exist(fullfile(directory, 'doc', 'LICENSE-APACHE'), 'file'), 2);
    index = fileread(fullfile(directory, 'packinfo', 'INDEX'));
    for name = ricemath.fluidfriction.functions()
        assert(~isempty(strfind(index, ['ricemath.fluidfriction.' name{1}])));
    end
    pkg('uninstall', '-local', 'ricemath-fluidfriction');
    assert(isempty(pkg('list')));
end

function uninstall_package()
    % Ensure a failed package assertion also uninstalls the temporary package.
    installed = pkg('list');
    if ~isempty(installed)
        pkg('uninstall', '-local', 'ricemath-fluidfriction');
    end
end

%!test
%! % Given a built gateway, when installed into a temporary prefix, then it loads and computes.
%! test_pkg();
