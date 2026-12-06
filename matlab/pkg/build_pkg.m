function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a platform-specific Octave package outside the source tree.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    existing = make_absolute_filename(out_dir);
    while ~exist(existing, 'dir')
        existing = fileparts(existing);
    end
    existing = canonicalize_file_name(existing);
    if strcmp(existing, root) || strncmp(existing, [root filesep], numel(root) + 1)
        error('ricemath:package:output', 'Package output must be outside the source tree');
    end
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                   'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, cargo{1}), 'Package version differs from Cargo.toml');
    name = ['ricemath-fluidfriction-' version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_fluidfriction_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    mkdir(fullfile(inst, 'doc'));
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), fullfile(inst, 'doc'));
    end
    write_text(fullfile(package, 'COPYING'), ...
               [fileread(fullfile(root, 'LICENSE-MIT')) sprintf('\n') ...
                fileread(fullfile(root, 'LICENSE-APACHE'))]);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    command = ['python3 -I ' shell_quote(generator) ' --list'];
    [status, names] = system(command);
    assert(status == 0, 'Could not list generated functions');
    index = sprintf('ricemath-fluidfriction >> Darcy friction and pressure drop\nFluid friction\n');
    for function_name = strsplit(strtrim(names), '\n')
        index = [index sprintf(' ricemath.fluidfriction.%s\n', function_name{1})];
    end
    write_text(fullfile(package, 'INDEX'), index);
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function write_text(filename, contents)
    file = fopen(filename, 'w');
    assert(file >= 0, ['Cannot write ' filename]);
    cleanup = onCleanup(@() fclose(file));
    fprintf(file, '%s', contents);
end

function quoted = shell_quote(value)
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end
