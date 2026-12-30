//! Run alone with HYPERDRIVE_TEST_ZIP set to the Linux release in addons.json.
//! The only account points to an empty folder in the test profile (#6357).
use super::*;
use crate::{addons, hyperdrive::{self, transfer::{self, edit::{self, Edit}}}};
use rf_win::fileops::Transfer;
use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::PathBuf;

struct Profile(PathBuf);

impl Drop for Profile {
    fn drop(&mut self) {
        hyperdrive::shutdown();
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "needs the pinned rclone zip, FUSE and its own process"]
fn an_installed_account_can_copy_open_edit_and_mount_files() {
    let zip = std::env::var("HYPERDRIVE_TEST_ZIP").unwrap();
    let dir = std::env::temp_dir().join(format!("rf-drive-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let _profile = Profile(dir.clone());
    unsafe { std::env::set_var("RUSTYFILES_CONFIG_DIR", &dir) };
    let list: addons::Manifest = serde_json::from_slice(include_bytes!("../../../../../addons.json")).unwrap();
    let mut info = list.addons.into_iter().find(|i| i.id == hyperdrive::ID).unwrap();
    info.files.get_mut(info.package_arch()).unwrap().url = zip;
    addons::install(&info, &|_, _| {}, &|| false).unwrap();
    let remote = dir.join("remote");
    let out = dir.join("out");
    let config = dir.join("rclone/rclone.conf");
    fs::create_dir(&remote).unwrap();
    fs::create_dir(&out).unwrap();
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, format!("[Work]\ntype = alias\nremote = {}\n", remote.display())).unwrap();
    MANAGER.lock().enabled = true;
    let client = hyperdrive::connect().unwrap();
    let generation = client.generation;
    assert_eq!(client.list_remotes(None).unwrap(), ["Work"]);
    let root = CloudPath::root("Work").unwrap();
    let tracker = Tracker::new(Box::new(|_, _, _| {}), Default::default());
    let name = "İzmir 12:34.txt";
    let local = dir.join(name);
    let bytes = b"A file with spaces and a colon in its name";
    fs::write(&local, bytes).unwrap();
    assert!(transfer::run(generation, Transfer::Copy, &[local], &root.address(), &tracker, |_| {}).unwrap());
    assert_eq!(fs::read(remote.join(name)).unwrap(), bytes);
    let src = root.child(name).unwrap();
    let copies = transfer::temp::download(generation, vec![src.clone()], true, &tracker).unwrap().unwrap();
    assert_eq!(fs::read(&copies.paths[0]).unwrap(), bytes);
    assert_eq!(fs::metadata(&copies.paths[0]).unwrap().permissions().mode() & 0o777, 0o600);
    drop(copies);
    assert!(transfer::run(generation, Transfer::Copy, &[src.address()], &out, &tracker, |_| {}).unwrap());
    assert_eq!(fs::read(out.join(name)).unwrap(), bytes);
    let change = |edit| edit::run(generation, root.clone(), edit, &tracker, &mut None).unwrap();
    assert!(change(Edit::Rename { old: name.into(), new: "renamed.txt".into(), dir: false }));
    assert!(change(Edit::Create { base: "Trips".into(), dir: true }));
    assert!(remote.join("Trips").is_dir());
    assert!(change(Edit::Delete(vec![("Trips".into(), true)])));
    assert!(!remote.join("Trips").exists());

    let point = PathBuf::from(folder("Work").unwrap());
    for read_only in [true, false] {
        MANAGER.lock().drives.items.push(Drive {
            name: "Work".into(), letter: None, read_only, phase: Phase::Opening, uncertain: false,
        });
        assert!(mount(generation, "Work", None, read_only, &tracker).unwrap());
        MANAGER.lock().drives.items[0].phase = Phase::Mounted;
        assert_eq!(fs::read(point.join("renamed.txt")).unwrap(), bytes);
        let write = fs::write(point.join("new.txt"), b"new");
        if read_only { assert!(write.is_err()); } else { write.unwrap(); }
        assert!(unmount(generation, "Work", None, read_only, false, &tracker).unwrap());
        MANAGER.lock().drives.items.clear();
        assert_eq!(remote.join("new.txt").exists(), !read_only);
    }
    assert_eq!(fs::read(remote.join("new.txt")).unwrap(), b"new");
    hyperdrive::shutdown();
    addons::remove(hyperdrive::ID).unwrap();
    assert!(config.is_file());
    assert!(hyperdrive::program().is_none());
}
