// SPDX-License-Identifier: MPL-2.0

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const LEGACY_DIR_NAME: &str = "yapcap";
const CURRENT_DIR_NAME: &str = "tanken";
const LEGACY_APP_ID: &str = "io.github.TopiCsarno.YapCap";
const SKIPPED_ENTRIES: [&str; 3] = ["logs", "refresh-owner.lock", "config-write.lock"];
const STAGING_SUFFIX: &str = ".migrating";
const MIGRATION_LOCK: &str = ".tanken-migration.lock";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MigrationReport {
    pub state_copied: bool,
    pub config_copied: bool,
}

pub struct MigrationRoots {
    pub state_root: PathBuf,
    pub cosmic_config_root: PathBuf,
    pub app_id: &'static str,
}

pub fn migrate_legacy_data() -> io::Result<MigrationReport> {
    if std::env::var_os("FLATPAK_ID").is_some() {
        return Ok(MigrationReport::default());
    }
    let Some(config_root) = dirs::config_dir() else {
        return Ok(MigrationReport::default());
    };
    migrate(&MigrationRoots {
        state_root: crate::config::state_parent_dir(),
        cosmic_config_root: config_root.join("cosmic"),
        app_id: crate::config::APP_ID,
    })
}

pub fn migrate(roots: &MigrationRoots) -> io::Result<MigrationReport> {
    let _lock = crate::refresh_owner::lock_file_exclusive(&roots.state_root.join(MIGRATION_LOCK))?;
    let legacy_state = roots.state_root.join(LEGACY_DIR_NAME);
    let current_state = roots.state_root.join(CURRENT_DIR_NAME);
    let state_copied = copy_tree_once(&legacy_state, &current_state, &|_| Ok(()))?;
    let path_rewrite = PathRewrite {
        from: format!("{}/", legacy_state.display()),
        to: format!("{}/", current_state.display()),
    };
    let config_copied = copy_tree_once(
        &roots.cosmic_config_root.join(LEGACY_APP_ID),
        &roots.cosmic_config_root.join(roots.app_id),
        &|staged| path_rewrite.apply_within(staged),
    )?;
    Ok(MigrationReport {
        state_copied,
        config_copied,
    })
}

struct PathRewrite {
    from: String,
    to: String,
}

impl PathRewrite {
    fn apply_within(&self, dir: &Path) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                self.apply_within(&entry.path())?;
            } else if file_type.is_file() {
                self.apply_to_file(&entry.path())?;
            }
        }
        Ok(())
    }

    fn apply_to_file(&self, path: &Path) -> io::Result<()> {
        let Ok(text) = fs::read_to_string(path) else {
            return Ok(());
        };
        if text.contains(&self.from) {
            fs::write(path, text.replace(&self.from, &self.to))?;
        }
        Ok(())
    }
}

fn copy_tree_once(
    from: &Path,
    to: &Path,
    finish_staged: &dyn Fn(&Path) -> io::Result<()>,
) -> io::Result<bool> {
    if !from.is_dir() || holds_data(to)? {
        return Ok(false);
    }
    let staging = staging_path(to);
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    copy_dir(from, &staging)?;
    finish_staged(&staging)?;
    if to.exists() {
        fs::remove_dir_all(to)?;
    }
    fs::rename(&staging, to)?;
    Ok(true)
}

fn staging_path(target: &Path) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(STAGING_SUFFIX);
    target.with_file_name(name)
}

fn holds_data(dir: &Path) -> io::Result<bool> {
    if !dir.exists() {
        return Ok(false);
    }
    for entry in fs::read_dir(dir)? {
        if !is_skipped(&entry?.file_name()) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    fs::set_permissions(to, fs::metadata(from)?.permissions())?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if is_skipped(&name) {
            continue;
        }
        let file_type = entry.file_type()?;
        let target = to.join(&name);
        if file_type.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn is_skipped(name: &OsStr) -> bool {
    SKIPPED_ENTRIES.iter().any(|skipped| name == *skipped)
}

#[cfg(test)]
mod tests;
