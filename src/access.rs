//! Per-user identity and host-side grants. A device's address is a label only.
use super::*;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub type Key = [u8; 32];
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn root() -> Res<PathBuf> {
    #[cfg(test)]
    return Ok(std::env::current_dir()?
        .join("work")
        .join(format!("identity-test-{}", std::process::id())));
    #[cfg(not(test))]
    {
        let base = std::env::var_os(if cfg!(windows) {
            "LOCALAPPDATA"
        } else {
            "HOME"
        })
        .filter(|v| !v.is_empty())
        .ok_or("No profile directory")?;
        let base = PathBuf::from(base);
        if !base.is_absolute() {
            return Err("Invalid profile directory".into());
        }
        Ok(base.join(if cfg!(windows) {
            "HearthDesk"
        } else {
            ".hearthdesk"
        }))
    }
}
#[cfg(any(target_os = "android", target_os = "ios"))]
pub static MOBILE: std::sync::OnceLock<Key> = std::sync::OnceLock::new();
pub fn identity() -> Res<Key> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    return MOBILE.get().copied().ok_or("No device identity".into());
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    load(&root()?)
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn load(dir: &Path) -> Res<Key> {
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(dir)?;
    let file = dir.join("device.key");
    if !file.try_exists()? {
        let k = snow::Builder::new(net::PATTERN.parse()?).generate_keypair()?;
        let mut opts = fs::OpenOptions::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        opts.write(true)
            .create_new(true)
            .open(&file)?
            .write_all(&k.private)?;
    }
    let key: Key = fs::read(file)?
        .try_into()
        .map_err(|_| "Invalid device identity")?;
    if key == [0; 32] {
        return Err("Empty identity".into());
    }
    Ok(key)
}
pub fn id(k: &Key) -> String {
    k.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn permitted(dir: &Path, k: &Key, only: bool) -> bool {
    let Ok(data) = fs::read_to_string(dir.join(id(k))) else {
        return false;
    };
    matches!(data.split_once(' '), Some(("control", _)))
        || (only && matches!(data.split_once(' '), Some(("view", _))))
}
pub fn grant(dir: &Path, k: &Key, only: bool, ip: Ipv4Addr) -> Res<()> {
    let mode = if only { "view" } else { "control" };
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dir.join(id(k)))?;
    f.write_all(format!("{mode} {ip}").as_bytes())?;
    Ok(())
}
pub fn grants(dir: &Path) -> Vec<(String, String)> {
    let mut out = vec![];
    if let Ok(entries) = fs::read_dir(dir) {
        for f in entries.flatten() {
            let name = f.file_name().to_string_lossy().to_string();
            if name.len() == 64 && name.bytes().all(|c| c.is_ascii_hexdigit()) {
                if let Ok(label) = fs::read_to_string(f.path()) {
                    out.push((name, label))
                }
            }
        }
    }
    out.sort();
    out
}
