use super::{MigrationReport, MigrationRoots, migrate};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const APP_ID: &str = "io.github.Ashex.Tanken";

fn roots(base: &Path) -> MigrationRoots {
    MigrationRoots {
        state_root: base.join("state"),
        cosmic_config_root: base.join("config/cosmic"),
        app_id: APP_ID,
    }
}

fn seed_legacy(base: &Path) {
    let account = base.join("state/yapcap/codex-accounts/codex-1");
    fs::create_dir_all(&account).unwrap();
    fs::set_permissions(
        base.join("state/yapcap/codex-accounts"),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    fs::write(account.join("auth.json"), "{\"token\":\"t\"}").unwrap();
    fs::write(base.join("state/yapcap/refresh-owner.lock"), "").unwrap();
    fs::create_dir_all(base.join("state/yapcap/logs")).unwrap();
    fs::write(base.join("state/yapcap/logs/yapcap.log"), "old").unwrap();

    let config = base.join("config/cosmic/io.github.TopiCsarno.YapCap/v700");
    fs::create_dir_all(&config).unwrap();
    let legacy_home = base.join("state/yapcap/codex-accounts/codex-1");
    fs::write(
        config.join("codex_managed_accounts"),
        format!(
            "[(id: \"codex-1\", codex_home: \"{}\")]",
            legacy_home.display()
        ),
    )
    .unwrap();
}

fn files_under(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

#[test]
fn migration_copies_state_and_config_and_points_paths_at_the_new_root() {
    let base = tempfile::tempdir().unwrap();
    seed_legacy(base.path());

    let report = migrate(&roots(base.path())).unwrap();

    assert_eq!(
        report,
        MigrationReport {
            state_copied: true,
            config_copied: true,
        }
    );
    let new_state = base.path().join("state/tanken");
    assert_eq!(
        fs::read_to_string(new_state.join("codex-accounts/codex-1/auth.json")).unwrap(),
        "{\"token\":\"t\"}"
    );
    let mode = fs::metadata(new_state.join("codex-accounts"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o700);
    assert!(!new_state.join("refresh-owner.lock").exists());
    assert!(!new_state.join("logs").exists());

    let legacy_root = format!("{}/", base.path().join("state/yapcap").display());
    let config = base.path().join("config/cosmic").join(APP_ID);
    for file in files_under(&config) {
        assert!(
            !fs::read_to_string(&file).unwrap().contains(&legacy_root),
            "{file:?}"
        );
    }
    let accounts = fs::read_to_string(config.join("v700/codex_managed_accounts")).unwrap();
    assert!(
        accounts.contains(
            &new_state
                .join("codex-accounts/codex-1")
                .display()
                .to_string()
        )
    );
    assert!(
        base.path()
            .join("state/yapcap/codex-accounts/codex-1/auth.json")
            .exists()
    );
}

#[test]
fn stray_lock_and_logs_do_not_count_as_migrated_data() {
    let base = tempfile::tempdir().unwrap();
    seed_legacy(base.path());
    let stray = base.path().join("state/tanken");
    fs::create_dir_all(stray.join("logs")).unwrap();
    fs::write(stray.join("config-write.lock"), "").unwrap();

    let report = migrate(&roots(base.path())).unwrap();

    assert!(report.state_copied);
    assert!(stray.join("codex-accounts/codex-1/auth.json").exists());
    let config = base.path().join("config/cosmic").join(APP_ID);
    let accounts = fs::read_to_string(config.join("v700/codex_managed_accounts")).unwrap();
    assert!(accounts.contains(&stray.join("codex-accounts/codex-1").display().to_string()));
}

#[test]
fn migration_never_overwrites_existing_tanken_data() {
    let base = tempfile::tempdir().unwrap();
    seed_legacy(base.path());
    fs::create_dir_all(base.path().join("state/tanken")).unwrap();
    fs::write(base.path().join("state/tanken/marker"), "keep").unwrap();

    let report = migrate(&roots(base.path())).unwrap();

    assert!(!report.state_copied);
    assert!(report.config_copied);
    assert_eq!(
        fs::read_to_string(base.path().join("state/tanken/marker")).unwrap(),
        "keep"
    );
    assert!(!base.path().join("state/tanken/codex-accounts").exists());
}

#[test]
fn interrupted_migration_is_restarted_from_a_clean_staging_dir() {
    let base = tempfile::tempdir().unwrap();
    seed_legacy(base.path());
    let staging = base.path().join("state/tanken.migrating");
    fs::create_dir_all(&staging).unwrap();
    fs::write(staging.join("partial"), "half").unwrap();
    let config_staging = base
        .path()
        .join("config/cosmic/io.github.Ashex.Tanken.migrating");
    fs::create_dir_all(&config_staging).unwrap();
    fs::write(config_staging.join("partial"), "half").unwrap();

    assert!(migrate(&roots(base.path())).unwrap().state_copied);

    assert!(!staging.exists());
    assert!(!config_staging.exists());
    assert!(
        !base
            .path()
            .join("config/cosmic/io.github.Ashex.migrating")
            .exists()
    );
    assert!(!base.path().join("state/tanken/partial").exists());
    assert!(
        base.path()
            .join("state/tanken/codex-accounts/codex-1/auth.json")
            .exists()
    );
}

#[test]
fn migration_without_legacy_data_does_nothing() {
    let base = tempfile::tempdir().unwrap();

    assert_eq!(
        migrate(&roots(base.path())).unwrap(),
        MigrationReport::default()
    );
    assert!(!base.path().join("state/tanken").exists());
}
