//! The dock's optional, session-only clipboard strip (#4875). Listen to CLIPBOARD, never PRIMARY.
//! A worker owns the desktop connection and the bounded history. Off means no connection and no store.

mod wayland;
mod x11;

use crossbeam_channel::{Receiver, Sender, TryRecvError, bounded};
use rf_core::cliphist::{Entry, Kept, Limits, Store};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const TEXT: &str = "text/plain;charset=utf-8";
const PNG: &str = "image/png";
const GNOME: &str = "x-special/gnome-copied-files";
const URIS: &str = "text/uri-list";
const PRIVATE: &str = "application/x-rustyfiles-dock-restore";
const MAX_TYPES: usize = 256;
const TIMEOUT: Duration = Duration::from_secs(2);

/// Check the whole offer before requesting even one byte. A password manager may advertise
/// ordinary text first, followed by a hint that this particular copy must not be recorded.
fn choose(types: &[String]) -> Option<usize> {
    if types.len() > MAX_TYPES || types.iter().any(|name| {
        let n = name.to_ascii_lowercase();
        n == PRIVATE || n.contains("passwordmanagerhint") || n.contains("keepass")
            || n.contains("excludeclipboardcontentfrommonitorprocessing") || n.contains("sensitive")
            || n == "application/x-kde-onlyreplaceempty"
    }) {
        return None;
    }
    [GNOME, URIS, PNG, TEXT, "UTF8_STRING", "text/plain", "STRING"]
        .iter().find_map(|want| types.iter().position(|name| name.eq_ignore_ascii_case(want)))
}

fn limit(mime: &str) -> usize {
    let limits = Limits::default();
    if mime.eq_ignore_ascii_case(PNG) { limits.max_image_bytes } else { limits.max_text_bytes }
}

fn decode(mime: &str, data: Vec<u8>) -> Option<Kept> {
    if data.is_empty() || data.len() > limit(mime) { return None; }
    if mime.eq_ignore_ascii_case(PNG) {
        let header = data.get(..24)?;
        if !header.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") { return None; }
        return Some(Kept::Image { png_or_dib: data, is_png: true });
    }
    let text = String::from_utf8(data).ok()?;
    if text.contains('\0') { return None; }
    if !mime.eq_ignore_ascii_case(GNOME) && !mime.eq_ignore_ascii_case(URIS) {
        return Some(Kept::Text(text));
    }
    let mut lines = text.lines();
    let move_ = if mime.eq_ignore_ascii_case(GNOME) {
        match lines.next()? { "cut" => true, "copy" => false, _ => return None }
    } else { false };
    let mut paths = Vec::new();
    for line in lines.filter(|s| !s.is_empty() && !s.starts_with('#')) {
        // Never silently change which files a cut will move.
        if paths.len() >= 4096 || line.contains("%00") { return None; }
        paths.push(crate::recent::file_uri_path(line)?);
    }
    (!paths.is_empty()).then_some(Kept::Files { paths, move_ })
}

fn formats(kept: &Kept) -> &'static [&'static str] {
    match kept {
        Kept::Text(_) => &[TEXT, "text/plain", "UTF8_STRING"],
        Kept::Image { .. } => &[PNG],
        Kept::Files { .. } => &[GNOME, URIS, "application/x-kde-cutselection"],
    }
}

fn encode(kept: &Kept, mime: &str) -> Option<Vec<u8>> {
    if !formats(kept).contains(&mime) { return None; }
    match kept {
        Kept::Text(text) => Some(text.as_bytes().to_vec()),
        Kept::Image { png_or_dib, .. } => Some(png_or_dib.clone()),
        Kept::Files { paths, move_ } => {
            if mime == "application/x-kde-cutselection" {
                return Some(vec![if *move_ { b'1' } else { b'0' }]);
            }
            let uris: Vec<_> = paths.iter().map(|p| crate::fileactions::file_uri(p)).collect();
            let content = if mime == GNOME {
                format!("{}\n{}", if *move_ { "cut" } else { "copy" }, uris.join("\n"))
            } else {
                uris.join("\r\n") + "\r\n"
            };
            Some(content.into_bytes())
        }
    }
}

enum Request {
    Snapshot(Sender<Vec<Entry>>),
    Copy(u64, Instant, Sender<bool>),
}

pub struct History {
    tx: Sender<Request>,
    active: Arc<AtomicBool>,
}

impl History {
    pub fn start() -> Option<Self> {
        let (tx, rx) = bounded(4);
        let active = Arc::new(AtomicBool::new(true));
        let session = Session { rx, active: active.clone(), store: Store::new(Limits::default()) };
        std::thread::Builder::new().name("dock-clipboard".into()).spawn(move || {
            // A compositor without data control has not granted clipboard-manager access.
            // Do not fall back to polling the focused app or the XWayland bridge.
            if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|s| !s.is_empty()) {
                let _ = wayland::run(session);
            } else {
                let _ = x11::run(session);
            }
        }).ok()?;
        Some(Self { tx, active })
    }

    pub fn snapshot(&self) -> Option<Receiver<Vec<Entry>>> {
        let (tx, rx) = bounded(1);
        self.tx.try_send(Request::Snapshot(tx)).ok()?;
        Some(rx)
    }

    pub fn copy(&self, id: u64) -> Option<Receiver<bool>> {
        let (tx, rx) = bounded(1);
        self.tx.try_send(Request::Copy(id, Instant::now(), tx)).ok()?;
        Some(rx)
    }
}

impl Drop for History {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Release);
    }
}

struct Session {
    rx: Receiver<Request>,
    active: Arc<AtomicBool>,
    store: Store,
}

impl Session {
    fn add(&mut self, entry: Kept) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        self.store.add(entry, now.as_millis() as u64);
    }

    fn serve(&mut self, mut restore: impl FnMut(&Kept) -> bool) -> bool {
        while self.active.load(Ordering::Acquire) {
            match self.rx.try_recv() {
                Ok(Request::Snapshot(out)) => {
                    let _ = out.send(self.store.entries().cloned().collect());
                }
                Ok(Request::Copy(id, at, out)) => {
                    let item = self.store.get(id).filter(|_| at.elapsed() < TIMEOUT).map(|e| e.kept.clone());
                    let copied = item.filter(|k| restore(k));
                    let _ = out.send(copied.is_some());
                    if let Some(item) = copied { self.add(item); }
                }
                Err(TryRecvError::Disconnected) => return false,
                Err(TryRecvError::Empty) => return true,
            }
        }
        false
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.store.clear(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opt_out_formats_override_plain_text_and_files_in_any_order() {
        for marker in ["x-kde-passwordManagerHint", "application/x-keepassxc", "application/x-kde-passwordManagerHint", PRIVATE] {
            assert_eq!(choose(&[GNOME.into(), TEXT.into(), marker.into()]), None);
        }
        assert_eq!(choose(&[TEXT.into(), PNG.into(), URIS.into(), GNOME.into()]), Some(3));
        assert_eq!(choose(&["text/html".into()]), None);
        assert_eq!(choose(&[String::from("text/plain;charset=UTF-8")]), Some(0));
    }

    #[test]
    fn copied_files_round_trip_and_a_cut_cannot_lose_paths() {
        let source = Kept::Files { paths: vec!["/tmp/two words".into(), "/tmp/ü%#".into()], move_: true };
        let data = encode(&source, GNOME).unwrap();
        assert_eq!(decode(GNOME, data), Some(source.clone()));
        let data = encode(&source, URIS).unwrap();
        assert_eq!(data, b"file:///tmp/two%20words\r\nfile:///tmp/%C3%BC%25%23\r\n");
        assert!(matches!(decode(URIS, data), Some(Kept::Files { move_: false, .. })));
        assert_eq!(encode(&source, "application/x-kde-cutselection").unwrap(), b"1");
        for bad in ["copy\n", "move\nfile:///tmp", "cut\nfile:///tmp\nfile://server/share", "cut\nfile:///a%00b"] {
            assert!(decode(GNOME, bad.as_bytes().to_vec()).is_none());
        }
    }

    #[test]
    fn no_partial_text_or_mislabeled_images() {
        assert_eq!(decode(TEXT, "hello\n世界".as_bytes().to_vec()), Some(Kept::Text("hello\n世界".into())));
        assert!(decode(TEXT, vec![b'a'; limit(TEXT) + 1]).is_none());
        assert!(decode(TEXT, vec![0xff]).is_none());
        assert!(decode(TEXT, b"a\0b".to_vec()).is_none());
        assert!(decode(PNG, vec![0; 24]).is_none());
    }

    #[test]
    fn switching_off_invalidates_queued_restores() {
        let (tx, rx) = bounded(4);
        let active = Arc::new(AtomicBool::new(true));
        let history = History { tx, active: active.clone() };
        let mut session = Session { rx, active, store: Store::new(Limits::default()) };
        session.add(Kept::Text("one".into()));
        let id = session.store.entries().next().unwrap().id;
        session.add(Kept::Text("two".into()));
        let receipt = history.copy(id).unwrap();
        assert!(session.serve(|k| *k == Kept::Text("one".into())));
        assert!(receipt.recv().unwrap());
        assert_eq!(session.store.entries().next().unwrap().id, id);
        let _pending = history.copy(id).unwrap();
        drop(history);
        assert!(!session.serve(|_| panic!("stale copy")));
    }
}
