# Releasing pyrmathfluidfriction to PyPI

The package `pyrmathfluidfriction` is published by the `publish` job of `.github/workflows/wheels.yml`
when a tag `py-v*` is pushed. The job uses PyPI trusted publishing: no token and no secret.
Nothing is uploaded by merging code; only the tag starts the upload.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. The fields are:

- PyPI project: `pyrmathfluidfriction`
- Owner: `ricemath`
- Repository: `ricemath-fluid-friction`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in the
root `Cargo.toml`, and the gate fails when they differ. Each PyPI release has a tag `py-v` followed by its version; the
CHANGELOG lists the releases.

## Release steps

1. Bump `version` in `python/pyproject.toml` to the new version, for example `0.1.1`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The `wheels` jobs build the wheels for each platform. The `publish` job checks that the version in
   `python/pyproject.toml` equals the tag without `py-v`, checks that every file in `dist` starts with
   `pyrmathfluidfriction-`, and then uploads them to PyPI.

A tag `v*` (the Rust release) does not start this workflow.
