// SPDX-License-Identifier: MPL-2.0

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::{Message, Task};

const EXTENSION_FILES: &[(&str, &[u8])] = &[
    (
        "launch.js",
        include_bytes!("../../browser/arizona/launch.js"),
    ),
    (
        "read-usage.js",
        include_bytes!("../../browser/arizona/read-usage.js"),
    ),
    (
        "worker.js",
        include_bytes!("../../browser/arizona/worker.js"),
    ),
    (
        "manifest.json",
        include_bytes!("../../browser/arizona/manifest.json"),
    ),
];
const SETUP_PAGE: &str = include_str!("../../browser/arizona/setup.html");

pub(super) fn open_setup_task() -> Task<Message> {
    Task::perform(open_setup(), |result| {
        if let Err(error) = &result {
            tracing::warn!(%error, "could not open Arizona browser setup");
        }
        cosmic::Action::App(Message::ArizonaBrowserSetupFinished(result.is_ok()))
    })
}

async fn open_setup() -> io::Result<()> {
    let root = crate::config::paths().state_dir.join("browser");
    let page = tokio::task::spawn_blocking(move || write_setup(&root)).await??;
    let url = reqwest::Url::from_file_path(page)
        .map_err(|()| io::Error::other("invalid browser setup path"))?;
    let status = tokio::process::Command::new("xdg-open")
        .arg(url.as_str())
        .status()
        .await?;
    if !status.success() {
        return Err(io::Error::other(format!("xdg-open returned {status}")));
    }
    Ok(())
}

fn write_setup(root: &Path) -> io::Result<PathBuf> {
    let extension = root.join("arizona");
    fs::create_dir_all(&extension)?;
    for (name, contents) in EXTENSION_FILES {
        write_if_changed(&extension.join(name), contents)?;
    }
    let page = root.join("setup.html");
    let extension = extension.canonicalize()?;
    let extension_path = extension
        .to_str()
        .ok_or_else(|| io::Error::other("browser extension path is not valid UTF-8"))?;
    let escaped_path = extension_path
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let html = SETUP_PAGE.replace("__YAPCAP_ARIZONA_PATH__", &escaped_path);
    write_if_changed(&page, html.as_bytes())?;
    page.canonicalize()
}

fn write_if_changed(path: &Path, contents: &[u8]) -> io::Result<()> {
    if fs::read(path).is_ok_and(|existing| existing == contents) {
        return Ok(());
    }
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("missing setup directory"))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(contents)?;
    temporary.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_places_the_page_next_to_a_complete_extension() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Browser Setup & \"test\" Ł");
        let page = write_setup(&root).unwrap();
        assert_eq!(page, root.join("setup.html"));
        let html = fs::read_to_string(page).unwrap();
        assert!(html.contains("Browser Setup &amp; &quot;test&quot; Ł/arizona/manifest.json"));
        assert!(!html.contains("__YAPCAP_ARIZONA_PATH__"));
        let manifest = root.join("arizona/manifest.json");
        let data: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
        for name in [
            data["background"]["service_worker"].as_str().unwrap(),
            data["content_scripts"][0]["js"][0].as_str().unwrap(),
            "read-usage.js",
        ] {
            assert!(root.join("arizona").join(name).is_file());
        }
        fs::write(&manifest, b"old").unwrap();
        write_setup(&root).unwrap();
        assert_eq!(fs::read(manifest).unwrap(), EXTENSION_FILES[3].1);
    }
}
