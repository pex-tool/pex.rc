// Copyright 2026 Pex project contributors.
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Cow;
use std::env;
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use fs_err as fs;
use scripts::Scripts;

use crate::Virtualenv;

trait Env {
    fn var_os(&self, name: impl AsRef<OsStr>) -> Option<OsString>;
}

struct AmbientEnv;

impl Env for AmbientEnv {
    fn var_os(&self, name: impl AsRef<OsStr>) -> Option<OsString> {
        env::var_os(name)
    }
}

pub fn discover<'a>(scripts: &mut Scripts) -> anyhow::Result<Virtualenv<'a>> {
    discover_internal(scripts, None, AmbientEnv)
}

fn discover_internal<'a>(
    scripts: &mut Scripts,
    search_from: Option<&Path>,
    env: impl Env,
) -> anyhow::Result<Virtualenv<'a>> {
    if let Some(venv_path) = env.var_os("VIRTUAL_ENV") {
        return Virtualenv::load(Cow::Owned(PathBuf::from(venv_path)), scripts)
            .context("Loading venv specified in VIRTUAL_ENV environment variable");
    }

    // See https://peps.python.org/pep-0832/ for the spec.
    let dir = if let Some(dir) = search_from {
        Cow::Borrowed(dir)
    } else {
        Cow::Owned(env::current_dir()?)
    };
    for path in dir.ancestors() {
        let candidate = path.join(".venv");
        if candidate.is_dir() {
            return Virtualenv::load(Cow::Owned(candidate), scripts).with_context(|| {
                format!(
                    "Loading .venv discovered starting from {dir}",
                    dir = dir.display()
                )
            });
        } else if candidate.is_file() {
            let file = fs::File::open(&candidate)?;
            if let Some(Ok(line)) = BufReader::new(file).lines().next() {
                let venv_dir = {
                    let dir_path = PathBuf::from(line);
                    if dir_path.is_relative() {
                        path.join(dir_path)
                    } else {
                        dir_path
                    }
                };
                return Virtualenv::load(Cow::Owned(venv_dir), scripts).with_context(|| {
                    format!(
                        "Loading venv discovered from .venv re-director file at {candidate}",
                        candidate = candidate.display()
                    )
                });
            } else {
                bail!(
                    "An invalid .venv re-director file with no content was discovered at \
                    {candidate} starting from {dir}.",
                    candidate = candidate.display(),
                    dir = dir.display()
                )
            }
        }
    }
    bail!(
        "VIRTUAL_ENV is not set in the environment and no .venv directory or re-direct file was \
        found at or above {dir}.",
        dir = dir.display()
    )
}

#[cfg(test)]
mod tests {
    use std::ffi::{OsStr, OsString};
    use std::path::PathBuf;

    use fs_err as fs;
    use rstest::rstest;
    use scripts::Scripts;
    use testing::{tmp_dir, venv_dir};

    use crate::pep_832::{Env, discover_internal};

    struct TestEnv(Option<OsString>);

    impl Env for TestEnv {
        fn var_os(&self, _name: impl AsRef<OsStr>) -> Option<OsString> {
            self.0.clone()
        }
    }

    #[rstest]
    fn test_discover(venv_dir: PathBuf) {
        let chroot = tmp_dir();
        assert!(discover_internal(&mut Scripts::Embedded, Some(&chroot), TestEnv(None)).is_err());
        assert!(
            discover_internal(
                &mut Scripts::Embedded,
                None,
                TestEnv(Some(chroot.clone().into_os_string()))
            )
            .is_err()
        );

        assert_ne!(Some(OsStr::new(".venv")), venv_dir.file_name());
        assert!(
            discover_internal(&mut Scripts::Embedded, venv_dir.parent(), TestEnv(None)).is_err()
        );

        let venv_path = chroot.join(".venv");
        fs::write(&venv_path, "").unwrap();
        assert!(discover_internal(&mut Scripts::Embedded, Some(&chroot), TestEnv(None)).is_err());

        let venv = discover_internal(
            &mut Scripts::Embedded,
            Some(&chroot),
            TestEnv(Some(venv_dir.clone().into_os_string())),
        )
        .unwrap();
        assert_eq!(&venv_dir, venv.prefix());

        let expected_venv_dir = venv_dir.canonicalize().unwrap();
        let subdir = chroot.join("subdir");
        let assert_discovered = || {
            let venv =
                discover_internal(&mut Scripts::Embedded, Some(&chroot), TestEnv(None)).unwrap();
            assert_eq!(&expected_venv_dir, &venv.prefix().canonicalize().unwrap());

            let venv =
                discover_internal(&mut Scripts::Embedded, Some(&subdir), TestEnv(None)).unwrap();
            assert_eq!(&expected_venv_dir, &venv.prefix().canonicalize().unwrap());
        };

        fs::write(&venv_path, venv_dir.to_str().unwrap()).unwrap();
        fs::create_dir(&subdir).unwrap();
        assert_discovered();

        // Test a classic .venv/ dir instead of a PEP-832 re-director file.
        fs::remove_file(&venv_path).unwrap();
        platform::link_dir(&venv_dir, &venv_path).unwrap();
        assert_discovered();
    }
}
