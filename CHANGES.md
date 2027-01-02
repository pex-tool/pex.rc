# Release Notes

## 0.40.2

This release fixes Windows venv creation to use `python-proxy` for `python{,w}.exe` and also fix
gui scripts to be executable from the console in addition to execution via double clicking on the
desktop, etc.

## 0.40.1

This release fixes `--inject-env` replacement handling introduced in 0.40.0 to work for
`pexrc inject` when run against PEXes built by older Pex versions without understanding of this
convention.

## 0.40.0

This release adds support to `pexrc -X build` for `--prefix` installs as an alternative to `--venv`
repositories. Along with this, `--prefix` installs of individual wheels are also now supported by
`--wheel`.

In addition `--inject-env` now supports env var replacement by prefixing the env var name with `=`.
For example, whereas the existing `--inject-env PATH=/usr/bin` only exports `PATH` as `/usr/bin`
when it is not already present in the environment, `--inject-env =PATH=/usr/bin` will replace `PATH`
in the environment if it is already present in the environment.

## 0.39.1

This release upgrades rustls to ensure PQC is always preferred when available.

## 0.39.0

This release adds support for PEP-832 virtual environment discovery to `pexrc -X build`.

## 0.38.0

This release adds support for parent directory bindings to `pexrc -X build --bind-resource-path`
(via trailing `..` path segments) as well as adding support for controlling zip entry file modes via
`pexrc -X build --modes` and interpolating `{pex.env.*}` for `--inject-env` values.

## 0.37.1

This release fixes the `pexrc -X build` venv repository resolver to skip collection of `uv`-specific
`uv_build.json` and `uv_cache.json` `.dist-info` metadata files. This ensures wheels resolved from
`uv` venvs are stable.

This release also updates `webpki-root-certs` from 1.0.9 to 1.0.10 in response to:
  https://rustsec.org/advisories/RUSTSEC-2026-0383.html

## 0.37.0

This release speeds up `pexrc -X build` by removing a RECORD parsing bottleneck and parallelizing
the remaining wheel metadata collection needed to perform a resolve. This nets a ~5x speedup in
resolves.

This release also fixes `pexrc -X build` ephemeral PEX execution to populate the PEX env var like
the normal boot process does.

## 0.36.0

This release adds support for resolving requirements from the ambient `VIRTUAL_ENV` when using
`pexrc -X build`.

## 0.35.0

This release adds support for augmenting PEX-INFO `build_properties` with `--build-properties`,
`--build-property` and `--record-git-state`.

In addition, any extra args after a trailing `--` are now correctly passed to ephemeral PEXes with
entry points by `pexrc -X build`.

## 0.34.1

This release fixes `pexrc -X build` to properly materialize PEP-660 editable wheels from `--venv`
repositories by doing a PEP-517 build of the editable project directory.

## 0.34.0

This release removes the `--project` support introduced in 0.33.0 in favor of fully supporting
PEP-440 direct reference URLs and Pip extensions to the format (`<project> @ <bare file path>`).
Only git is supported for VCS direct references but `#subdirectory=<subdir>` is supported for all
source urls (git, sdists, other source archives and source directories).

## 0.33.0

This release adds initial support for `--project`s to `pexrc -X build`. This allows building a PEX
from a local Python project given `--wheels` or `--venv`s that can supply its build system and
dependencies.

## 0.32.1

This release fixes `--sh-boot` mode to respect `PEX_PYTHON` and `PEX_PYTHON_PATH`. Previously, only
`PATH` was consulted in the search for Python interpreters in the `/bin/sh` boot code.

See: https://github.com/pex-tool/pex/issues/3289

## 0.32.0

This release adds sources support with:
+ `-D` / `--sources-directory`
+ `-P` / `--package`
+ `-M` / `--module`

## 0.31.0

This release adds support for `--exe` to `pexrc -X build`. As with Pex, there is full support for
PEP-723 script metadata.

## 0.30.0

This release adds special support for ephemeral PEXes to the Pex repl. You can now execute
`pex.retain(<path>)` to retain the ephemeral PEX at the designated path (`ephemeral.pexrc` in the
current directory by default).

## 0.29.1

This release fixes the `--pex-path` argument to `pexrc -X build` to be optional.

## 0.29.0

This release wires all remaining un-plumbed PEX-INFO options through `pexrc -X build`:
+ `--pex-path`
+ `--no-strip-pex-env`
+ `--inject-env`
+ `--inject-python-args`
+ `--inject-args`
+ `--bind-resource-path`
+ `--runtime-pex-root`
+ `--max-install-jobs`
+ `--venv-bin-path`
+ `--non-hermetic-venv-scripts`
+ `--venv-system-site-packages`
+ `--emit-warnings`

In addition, you can set `pexrc --pex-root` to control the build-time `PEXRC_ROOT`.

## 0.28.0

This release adds support for interpreter selection options in `pexrc -X build` and
`pexrc python inspect`:
+ `--interpreter-constraint`
+ `--interpreter-selection-strategy`
+ `--python-path`

In addition `pexrc python inspect` gains an `--all` option to inspect all available Pythons within
the interpreter selection constraint options mentioned above.

Finally, use reflink where available in `pexrc` to better isolate the cache from items borrowed
from it.

## 0.27.0

This release adds support for `--include-tools` to `pexrc -X build`. This option just acts as an
assertion that `pexrc` was built with tool support. If it wasn't and the command fails as a result,
you still have to go find a `pexrc` built with tool support.

In addition, a resolver bug that would let some requirements silently go unsatisfied is fixed and
resolution error messages are improved.

Finally, all `pexrc` errors are now rendered to the console in red when colors are supported /
enabled.

## 0.26.0

This release adds support for `--target python3.14` and `--target pypy3.11`; i.e.: `python` is
treated as if `cpython` was specified, and the need for the `-` separator between the python
implementation and the version is no longer required. This allows a natural spelling of a local
target on unix hosts via the typical Python binary names.

In addition, `pexrc -X build` ephemeral PEXes are now executed under the preferred interpreter. For
`--venv` repositories, with no `--target`s specified, this is the base interpreter of the 1st listed
`--venv`. If there are `--target`s specified though, the base interpreter of the 1st listed `--venv`
that satisfies the resolve for the 1st listed `--target` is used.

## 0.25.0

This release add support for several `pex` features to `pexrc -X build`:
+ `--python-shebang`: Set a custom PEX shebang.
+ `--inherit-path`: Allow the PEX to inherit from `PYTHONPATH`.
+ `--exclude`: Exclude certain transitive dependencies.
+ `--override`: Override certain transitive dependencies with others.
+ `--ignore-errors`: Ignore resolution errors (missing transitive dependencies).

In addition, when specifying no requirements, but specifying either `--wheels` or `--venv`s, all
available applicable wheels for the selected `--target`s will be resolved.

## 0.24.0

This release adds support for flame graph profiles by adding `PEXRC_FLAME_PROFILE=<path>` for both
`pexrc` runs and PEX runs. These can be processed for viewing using the `inferno-flamegraph` tool
from the `inferno` crate.

Additionally, profiling support is now opt in via the `profiling` feature which is supported by the
`package` tool with the `--enable-profiling` option.

## 0.23.0

This release introduces a wheel cache for improved `pexrc -X build` performance along with improved
logging via the tracing crate ecosystem. Of note, `PEXRC_JSON_PROFILE=<path>` can be added to both
`pexrc` runs and PEX runs to generate a json profile file that can be loaded in Chrome or via
https://ui.perfetto.dev/.

In addition, this release fixes a bug in `--venv` resolution for wheels with atypical but valid
`*.data/` files.

## 0.22.0

This release adds `pexrc -X build` support for specifying an entry point (
`-e`|`--entry-point`|`--module` or `-c`|`--script`|`--console-script`). It also adds support for
pass through args when building and running an ephemeral PEX.

## 0.21.0

This release adds `pexrc -X build` support for venvs. Now PEXes can be built using venvs as wheel
repositories.

## 0.20.1

This release fixes `--sh-boot` handling.

## 0.20.0

This release adds `pexrc extract` support for venvs. Previously wheels could only be extracted from
PEXes.

## 0.19.0

This release fixes Windows `pexrc` and Windows `PEX_TOOLS` to output paths Posix-style when running
in a Posix shell like git bash. A new `--path-style {auto,posix,windows}` option is added to the
relevant commands on Windows to override the path output style auto-detection.

## 0.18.0

This release adds support for the `platforms` `PEX_TOOL` for listing the platforms the PEX is able
to run on.

## 0.17.0

This release adds the `-X` flag to `pexrc` to enable experimental sub-commands for use at your
own risk. The `pexrc build` subcommand is the first such experiment.

## 0.16.5

This release fixes another bug in Python release candidate handling that the 0.16.3 release missed.

## 0.16.4

This release fixes handling of macOS Python Framework builds.

## 0.16.3

This release fixes Python release candidate handling.

## 0.16.2

This release fixes `pexrc inject` target platform detection to handle wheels with compressed tag
sets.

## 0.16.1

This release fixes interpreter detection for `pyenv` shims on unix. Previously the cache of
interpreter information for the shimmed Python was based on the shim and not the Python executable
it resolved to.

In addition, interpreter discovery on Windows is fixed to only discover `python.exe` / `pypy.exe`.
The windowed versions are resolved based off the console versions just in time when needed.

## 0.16.0

This release fixes interpreter discovery for Windows. The [PEP-514 spec](
https://peps.python.org/pep-0514/) is now implemented while also searching further on the 
`PEX_PYTHON_PATH` or `PATH` as appropriate.

In addition, the new `pexrc python {list,inspect}` tools allow insight into the `pexrc` interpreter
discovery mechanism.
 
## 0.15.0

This release adds defaults for Linux and Windows for the `platform_release` environment marker when
generating platform details via `pexrc platform python <spec>`. Now the only `<unknown>` marker
when using a spec is the `platform_version` which is actively antagonistic to any likely real-world
use.

This release also fixes injected windowed PEXes launched with `pythonw.exe` on Windows. Previously
these would incorrectly re-exec with `python.exe` and display a console.

## 0.14.0

This release adds `pexrc platform {info,python}` for displaying both local and foreign platform
information. The machinery powering `pexrc python platform` was ported from Python to Rust, yielding
a little more than 10% cold cache startup time improvement for injected PEXes.

## 0.13.2

This release has injected PEXes using PEP-829 `.start` files to affect `PEX_EXTRA_SYS_PATH`
`sys.path` mutation instead of `.pth` import lines. Although the `.pth` file is still emitted for
maximum compatibility with third party code, the `PEX_EXTRA_SYS_PATH.pth` file will no longer be
emitted for PEX venvs using Python 3.20 and greater. See [PEP-829](https://peps.python.org/pep-0829)
and the [3.15 notes](https://docs.python.org/3.15/whatsnew/3.15.html#whatsnew315-startup-files).

## 0.13.1

This release eliminates an erroneous application starting cursor that would persist for several
seconds when a gui was launched via python-proxyw on Windows.

## 0.13.0

This release brings support for `gui-scripts` and `pythonw.exe` on Windows.

## 0.12.6

This release fixes generation of `--sh-boot` headers on Windows.

## 0.12.5

This release fixes wheel metadata discovery to be robust to non-normalized wheel names, metadata
directory names, or any combination of the two.

## 0.12.4

This release fixes extras handling when resolving a PEX's wheels.

## 0.12.3

This release fixes platform tag detection for macOS arm64 and Windows arm64 and amd64.

## 0.12.2

This release fixes the `venv` PEX tool from trampling Pip provided by PEX deps when `--pip` is
specified. At parity with Pex, a warning is issued if `--collisions-ok`; otherwise the tool exits
with an error message explaining the conflict and the remedies.

Additionally, the `repository extract` tool is changed to wait forever when `--serve`ing instead
of timing out at 5 seconds if the server fails to come up. This is, again, at parity with Pex. In
this case however, a `--timeout` option is added to control this.

## 0.12.1

This release fixes the `venv` PEX tool `--pip` option for Python 2.7.

## 0.12.0

This release introduces `pexrc inject --jobs` to control maximum parallelism when injecting PEXes
with native runtimes bringing parity with the equivalent Pex feature.

Additionally, this release fixes `pexrc inject` target detection for `linux_*` wheels; previously
only `{many,musl}linux` wheels were handled.

Finally, `--source` extraction from directory PEXes and for console scripts is fixed for the
`repository extract` PEX tool.

## 0.11.2

This release fixes another `repository info` `PEX_TOOLS` bug, fixes an inconsistency in interpreter
constraint rendering for CPython threaded and non-threaded implementations and fixes PEXrc venvs
missing `PEX_EXTRA_SYS_PATH` handling.

## 0.11.1

This release fixes bugs in the `repository {info,extract}` `PEX_TOOLS`.

## 0.11.0

This release adds support for PEX-INFO `overridden` and `excluded` dependencies.

## 0.10.0

This release adds support for `PEX_ROOT`. When `PEXRC_ROOT` is set in the environment, it is still
preferred, but if not, a subdir of `PEX_ROOT` will be used to house the pexrc cache.

Additionally, if the final calculated pexrc cache root is not writable, a temporary cache dir will
be established and a warning issued just as is the case for Pex.

## 0.9.2

This release fixes injected `--sh-boot` PEXes to have the same interpreter selection logic as PEX.

## 0.9.1

This release fixes injected PEXes to properly resolve from legacy PEXes on the PEX_PATH at runtime
when those legacy PEXes expose items from the wheel .data/ dir in wheel chroot stashes.

## 0.9.0

This release adds support for auto-scoping the clibs and python-proxies injected into PEXes when
the PEX contains native wheels. For pure-Python PEXes, you still need to pare down manually using
`--target`.

## 0.8.0

This release adds support for "un-spreading" legacy PEX wheel chroots when injecting a PEXrc and
also for proper spreading of injected wheels at runtime. This covers all content delivered via
wheel .data/ dirs that was previously not handled by `pexrc`.

## 0.7.1

This release fixes injected `--sh-boot` PEXes to honor `PEX_TOOLS=1` and be robust to underlying
venv breaks due to system Python upgrades or uninstalls.

## 0.7.0

This release adds support for PEX_TOOLS when `pexrc` is built with the `tools` feature; e.g.:
```console
PEXRC_CLIB_FEATURES=tools cargo build ...
```

Releases now ship with this feature enabled.

## 0.6.0

This release adds support for installing venv console scripts.

## 0.5.0

This release wires PEX_VERBOSE to logging levels for both the `pexrc` tool and the runtime of the
injected PEXes it creates.

## 0.4.1

This release fixes user code support for `--no-pre-install-wheels` injected PEXes.

## 0.4.0

This release adds support for injecting `--no-pre-install-wheels` PEXes of all layout types.

## 0.3.1

This release fixes user code support for `--layout {loose,packed}` injected PEXes.

## 0.3.0

Add support for injecting `--layout loose` PEXes.

## 0.2.0

Add support for injecting `--layout packed` PEXes.

## 0.1.0 

Initial release.

