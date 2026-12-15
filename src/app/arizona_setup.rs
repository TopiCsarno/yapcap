// SPDX-License-Identifier: MPL-2.0

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::{AppModel, Message, Task};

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
];
const FIREFOX_MANIFEST: &[u8] = include_bytes!("../../browser/arizona/manifest.json");
const SIGNED_XPI_NAME: &str = "yapcap-arizona-0.1.1.xpi";
const SIGNED_XPI: &[u8] = include_bytes!("../../browser/arizona/yapcap-arizona-0.1.1.xpi");
const SETUP_PAGE: &str = include_str!("../../browser/arizona/setup.html");

impl AppModel {
    pub(super) fn open_arizona_browser_setup(&mut self) -> Task<Message> {
        self.arizona_dashboard.setup_error = false;
        Task::perform(open_setup(), |result| {
            if let Err(error) = &result {
                tracing::warn!(%error, "could not open Arizona browser setup");
            }
            cosmic::Action::App(Message::ArizonaBrowserSetupFinished(result.is_ok()))
        })
    }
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
    let firefox = root.join("arizona");
    let chrome = root.join("arizona-chrome");
    write_extension(&firefox, FIREFOX_MANIFEST)?;
    write_extension(&chrome, &chrome_manifest()?)?;
    let xpi = root.join(SIGNED_XPI_NAME);
    write_if_changed(&xpi, SIGNED_XPI)?;
    let html = SETUP_PAGE
        .replace("__YAPCAP_ARIZONA_XPI_NAME__", SIGNED_XPI_NAME)
        .replace("__YAPCAP_ARIZONA_FIREFOX_PATH__", &escape_path(&firefox)?)
        .replace("__YAPCAP_ARIZONA_CHROME_PATH__", &escape_path(&chrome)?);
    let page = root.join("setup.html");
    write_if_changed(&page, html.as_bytes())?;
    page.canonicalize()
}

fn chrome_manifest() -> io::Result<Vec<u8>> {
    let mut manifest: serde_json::Map<String, serde_json::Value> =
        serde_json::from_slice(FIREFOX_MANIFEST).map_err(io::Error::other)?;
    manifest.remove("browser_specific_settings");
    manifest.insert(
        "background".into(),
        serde_json::json!({ "service_worker": "worker.js", "type": "module" }),
    );
    serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)
}

fn write_extension(extension: &Path, manifest: &[u8]) -> io::Result<()> {
    fs::create_dir_all(extension)?;
    for (name, contents) in EXTENSION_FILES {
        write_if_changed(&extension.join(name), contents)?;
    }
    write_if_changed(&extension.join("manifest.json"), manifest)
}

fn escape_path(path: &Path) -> io::Result<String> {
    let path = path.canonicalize()?;
    let path = path
        .to_str()
        .ok_or_else(|| io::Error::other("browser extension path is not valid UTF-8"))?;
    Ok(path
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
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
        let xpi = root.join(SIGNED_XPI_NAME);
        assert_eq!(fs::read(&xpi).unwrap(), SIGNED_XPI);
        assert!(html.contains(&format!("href=\"{SIGNED_XPI_NAME}\"")));
        assert!(html.contains("Browser Setup &amp; &quot;test&quot; Ł/arizona/manifest.json"));
        assert!(html.contains("Browser Setup &amp; &quot;test&quot; Ł/arizona-chrome"));
        assert!(!html.contains("__YAPCAP_ARIZONA_"));
        let firefox_path = root.join("arizona/manifest.json");
        let chrome_path = root.join("arizona-chrome/manifest.json");
        let firefox: serde_json::Value =
            serde_json::from_slice(&fs::read(&firefox_path).unwrap()).unwrap();
        let chrome: serde_json::Value =
            serde_json::from_slice(&fs::read(&chrome_path).unwrap()).unwrap();
        assert_eq!(
            firefox["background"]["scripts"],
            serde_json::json!(["worker.js"])
        );
        assert!(firefox["background"].get("service_worker").is_none());
        assert_eq!(chrome["background"]["service_worker"], "worker.js");
        assert!(chrome["background"].get("scripts").is_none());
        assert!(chrome.get("browser_specific_settings").is_none());
        assert_eq!(chrome["host_permissions"], firefox["host_permissions"]);
        assert_eq!(chrome["content_scripts"], firefox["content_scripts"]);
        for directory in ["arizona", "arizona-chrome"] {
            for (name, contents) in EXTENSION_FILES {
                assert_eq!(
                    fs::read(root.join(directory).join(name)).unwrap(),
                    *contents
                );
            }
        }
        fs::write(&firefox_path, b"old").unwrap();
        fs::write(&xpi, b"old").unwrap();
        fs::write(&chrome_path, b"old").unwrap();
        write_setup(&root).unwrap();
        assert_eq!(fs::read(xpi).unwrap(), SIGNED_XPI);
        assert_eq!(fs::read(firefox_path).unwrap(), FIREFOX_MANIFEST);
        assert_eq!(fs::read(chrome_path).unwrap(), chrome_manifest().unwrap());
    }
}
