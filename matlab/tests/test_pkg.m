function test_pkg()
    % TEST_PKG Install and exercise an isolated binary Octave package.
    % Copyright (c) 2026 Kevin J. Rice
    root = tempname();
    mkdir(root);
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    cleanup = onCleanup(@() restore_package(root, saved_path, prefix, archprefix, list));
    addpath('matlab/pkg');
    archive = build_pkg(fullfile(root, 'build'), which('ricemath_fluidfriction_mex'));
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(root, 'installed'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'packages'));
    pkg('install', '-local', archive);
    rmpath('matlab/src', 'matlab/generated', 'target/matlab');
    clear ricemath_fluidfriction_call ricemath_fluidfriction_mex;
    pkg('load', 'ricemath-fluidfriction');
    assert(strncmp(which('ricemath_fluidfriction_mex'), root, numel(root)));
    assert(strncmp(which('ricemath_fluidfriction_call'), root, numel(root)));
    assert(ricemath.fluidfriction.laminar(1000), 64 / 1000);
    assert(isa(ricemath.fluidfriction.laminar(single(1000)), 'single'));
    installed = pkg('list');
    assert(numel(installed), 1);
    directory = installed{1}.dir;
    assert(exist(fullfile(directory, 'packinfo', 'LICENSE-MIT'), 'file'), 2);
    assert(exist(fullfile(directory, 'packinfo', 'LICENSE-APACHE'), 'file'), 2);
    index = fileread(fullfile(directory, 'packinfo', 'INDEX'));
    for name = ricemath.fluidfriction.functions()
        assert(~isempty(strfind(index, ['ricemath.fluidfriction.' name{1}])));
    end
    pkg('uninstall', '-local', 'ricemath-fluidfriction');
    assert(isempty(pkg('list')));
end

function restore_package(root, saved_path, prefix, archprefix, list)
    % Restore package configuration even when an assertion fails.
    pkg('local_list', fullfile(root, 'packages'));
    installed = pkg('list');
    if ~isempty(installed)
        pkg('uninstall', '-local', 'ricemath-fluidfriction');
    end
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    path(saved_path);
    clear ricemath_fluidfriction_call ricemath_fluidfriction_mex;
    rmdir(root, 's');
end

%!test
%! % Given a built gateway, when installed into a temporary prefix, then it loads and computes.
%! test_pkg();
