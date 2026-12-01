pub mod client;
pub mod cloud_id;
pub mod files;
pub mod git;
pub mod hub;
pub mod launch;
pub mod persist;
pub mod ports;
mod power;
pub mod pty;
pub mod relay;
pub mod remote;
pub mod screen;
pub mod serve;
pub mod sshconfig;
pub mod transcripts;
pub mod worktree;

use std::path::PathBuf;
use std::sync::Arc;

pub fn default_data_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("nmux-rs"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|d| d.join("nmux-rs"))
    }
}

pub async fn run(config: hub::Config) -> anyhow::Result<()> {
    let data_dir = config.data_dir.clone();
    for problem in nmux_core::agents::use_overrides(own_rules(&data_dir.join("agent-detection"))) {
        eprintln!("[nmux] agent-detection: {problem}");
    }
    let hub = hub::Hub::new(config);

    let ticker = Arc::downgrade(&hub);
    std::thread::Builder::new().name("nmux-tick".into()).spawn(move || {
        while let Some(hub) = ticker.upgrade() {
            hub.tick();
            drop(hub);
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    })?;

    serve::run(hub, &data_dir).await
}

fn own_rules(dir: &std::path::Path) -> std::collections::HashMap<String, String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Default::default() };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .filter_map(|path| Some((path.file_stem()?.to_str()?.to_lowercase(), std::fs::read_to_string(&path).ok()?)))
        .collect()
}
