//! Network places on Linux through GVfs, the way GNOME's own file manager reaches them: `gio mount` connects a share
//! (`smb://server/share`, `sftp://host/`, `dav://`, `nfs://`...), and GVfs shows it as an ordinary folder under
//! `$XDG_RUNTIME_DIR/gvfs`, which the rest of rustyfiles reads like any other.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The schemes GVfs mounts that an address may start with.
const SCHEMES: [&str; 7] = ["smb://", "sftp://", "ssh://", "dav://", "davs://", "nfs://", "afp://"];

/// Whether `text` is a network address to connect with GVfs (`smb://server/share`).
pub fn is_uri(text: &str) -> bool {
    let t = text.trim();
    SCHEMES.iter().any(|s| t.len() > s.len() && t[..s.len()].eq_ignore_ascii_case(s))
}

/// Where GVfs shows its mounts (`/run/user/1000/gvfs`).
fn root() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()).map(|d| PathBuf::from(d).join("gvfs"))
}

/// Connects `uri` (asking for nothing: a guest or a saved login) and returns the folder it is seen at. Waits at most
/// `limit`; run it off the UI thread.
pub fn mount(uri: &str, limit: Duration) -> anyhow::Result<PathBuf> {
    let uri = uri.trim();
    anyhow::ensure!(is_uri(uri), "not a network address: {uri}");
    if let Some(p) = local_path(uri, limit) {
        return Ok(p);
    }
    // `-a`: as a guest when the server lets one in; stdin closed, so a share that wants a password fails instead of
    // waiting for one typed on a terminal nobody sees
    let mut last = String::new();
    for args in [vec!["mount", "-a", uri], vec!["mount", uri]] {
        match run_gio(&args, limit) {
            Ok(_) => {
                if let Some(p) = local_path(uri, limit) {
                    return Ok(p);
                }
            }
            // (the guest try's error says why, "No such file or directory"; the second try's is only that it asks for a
            // login, which is kept when it comes)
            Err(e) if last.is_empty() || e == ASKS_LOGIN => last = e,
            Err(_) => {}
        }
    }
    // (an address below a share mounts the share: `gio info` then finds the folder in it)
    if let Some(p) = local_path(uri, limit) {
        return Ok(p);
    }
    anyhow::bail!("{uri}: {}", if last.is_empty() { "could not connect".to_string() } else { last })
}

/// What a failed mount says when the place wants a user name and password (rustyfiles cannot ask for them yet).
const ASKS_LOGIN: &str = "the server asks for a user name and password";

/// The local folder of a mounted address (`gio info`'s "local path"), or `None` when it is not mounted.
fn local_path(uri: &str, limit: Duration) -> Option<PathBuf> {
    let out = run_gio(&["info", "-a", "standard::name", uri], limit).ok()?;
    out.lines().find_map(|l| l.trim().strip_prefix("local path: ")).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Runs `gio` with `args`, stdin closed, and returns its output; its error text when it fails or takes over `limit`.
fn run_gio(args: &[&str], limit: Duration) -> Result<String, String> {
    let mut child = Command::new("gio")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("gio: {e}"))?;
    let began = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = child.wait_with_output().map_err(|e| e.to_string())?;
                let text = String::from_utf8_lossy(&out.stdout).into_owned();
                if status.success() {
                    return Ok(text);
                }
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                // (asked for a login, gio prints the question on stdout and says nothing on stderr)
                return Err(if text.contains("Authentication Required") { ASKS_LOGIN.to_string() } else { err });
            }
            Ok(None) if began.elapsed() < limit => std::thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("the server did not answer in time".into());
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// The network places GVfs has mounted, by name ("docs on server"), each with its folder.
pub fn mounts() -> Vec<(String, PathBuf)> {
    let Some(root) = root() else { return Vec::new() };
    let Ok(rd) = std::fs::read_dir(&root) else { return Vec::new() };
    let mut out: Vec<(String, PathBuf)> = rd.flatten().map(|e| (mount_name(&e.file_name().to_string_lossy()), e.path())).collect();
    out.sort_by(|a, b| rf_core::sort::natural_cmp(&a.0, &b.0));
    out
}

/// A readable name for a GVfs mount folder: `smb-share:server=nas,share=docs` is "docs on nas", `sftp:host=box,user=me`
/// "me on box". Pure.
pub(crate) fn mount_name(folder: &str) -> String {
    let Some((kind, rest)) = folder.split_once(':') else { return folder.to_string() };
    let field = |k: &str| rest.split(',').find_map(|kv| kv.split_once('=').filter(|(key, _)| *key == k).map(|(_, v)| unescape(v)));
    let host = field("server").or_else(|| field("host"));
    let what = field("share").or_else(|| field("user")).or_else(|| field("prefix").map(|p| p.trim_matches('/').to_string()).filter(|p| !p.is_empty()));
    match (what, host) {
        (Some(w), Some(h)) => format!("{w} on {h}"),
        (None, Some(h)) => h,
        _ => kind.to_string(),
    }
}

/// GVfs writes characters a key cannot hold as `%xx`.
fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Whether `p` is inside a GVfs mount (a network folder: slower, and not watched).
pub fn is_mounted_path(p: &Path) -> bool {
    root().is_some_and(|r| p.starts_with(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_addresses_are_told_apart() {
        assert!(is_uri("smb://nas/docs"));
        assert!(is_uri(" SFTP://me@box/home "));
        assert!(!is_uri("smb://"), "a scheme alone is no place");
        assert!(!is_uri("/home/me"));
        assert!(!is_uri("https://example.com"));
        assert!(!is_uri("ftp://host/"), "FTP is rustyfiles' own");
    }

    #[test]
    fn mount_folders_get_readable_names() {
        assert_eq!(mount_name("smb-share:server=127.0.0.1,share=rftest"), "rftest on 127.0.0.1");
        assert_eq!(mount_name("sftp:host=box.local,user=me"), "me on box.local");
        assert_eq!(mount_name("dav:host=cloud,ssl=true,prefix=%2Fremote.php%2Fwebdav"), "remote.php/webdav on cloud");
        assert_eq!(mount_name("smb-share:server=nas,share=my%20files"), "my files on nas");
        assert_eq!(mount_name("odd"), "odd");
    }

    #[test]
    fn a_missing_gio_or_address_fails_instead_of_waiting() {
        assert!(mount("/not/a/uri", Duration::from_millis(100)).is_err());
    }
}
