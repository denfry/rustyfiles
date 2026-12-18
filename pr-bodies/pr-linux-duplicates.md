**What was wrong** (link the issue)

On Linux, the Duplicates tab of Disk usage never found anything. `rf_linux::duplicates` was a stand-in whose `DupScan` came back done straight away with no groups, and `unchanged()` always said no. Linux port tracking: #3204.

This builds on #3789 (the Linux disk usage tree). The search walks that tree, so the first commit here is #3789's. Only the second one, "The Duplicates tab finds identical files on Linux", belongs to this PR.

**What this changes**

`crates/rf-linux/src/platform/duplicates.rs` takes the place of the stub. It is rf-win's search with the Windows calls replaced, and has the same API and the same three steps: the same size from the tree, then the same first 64 KB, then the same whole content. Hard links of one file count as one file. rf-app doesn't change.

What's different on Linux:
- The hash is SHA-256, because rf-linux already depends on `sha2` and not on BLAKE3. Reading the disk is the slow part anyway.
- Reading runs on a small pool of scoped threads at nice 10 instead of rayon, which rf-linux doesn't have. There is one reader on a spinning disk and four otherwise, from `drives::seek_penalty`, the same rule as on Windows.
- Only regular files are opened. The check uses `lstat` before the open and the open file's own metadata after it. A file that turned into a named pipe since the tree was built would block `open` forever. This path skips it and counts it as skipped.
- A file's identity is (device, inode). `modified` is the mtime converted to a FILETIME, because rf-app shows it and compares it as one.
- Protected files, which are never ticked automatically (#3251), are those under `/usr`, `/bin`, `/sbin`, `/lib*`, `/etc`, `/boot`, `/opt`, `/var`, `/snap`, `/nix` and `/gnu`, under `~/.local/share/flatpak` and `~/.local/share/Trash`, and in a mounted disk's `.Trash` or `.Trash-<uid>` folder. Matching is by whole folder name and case-sensitive, so `/usr-backup` doesn't count as `/usr`.

**How I tried it** (Windows version, the steps; a screenshot, or a short GIF for anything that moves. Please try it yourself if you can: a change we have seen working is merged sooner.)

On Ubuntu 25.04 (x86_64), with an optimized build (`--profile fast`), a separate config dir and `RUSTYFILES_MULTI_INSTANCE=1`, on an X11 display.

I made a folder with three copies of a 30 MB file in different subfolders and two copies of a 2 MB file, one of which also has a hard link. I also added a pair of identical 11-byte text files, which fall under the 1 MB minimum, and one unique 5 MB file. Then I opened Show disk usage on the folder, went to Duplicates and clicked Find duplicates:
- I got two groups: "28.6 MB × 3, 57.2 MB could be freed" and "1.91 MB × 2". The copy with the hard link showed "+1 hard link" and was the one left unticked. The small and unique files weren't listed. The times showed as "3 min ago", so the FILETIME conversion is right.
- "Move 3 to the Recycle Bin (59.1 MB)" asked for confirmation, and after I confirmed, the three copies were in `~/.local/share/Trash/files` with their `.trashinfo`. The tab's totals dropped from 96.3 MB / 9 files to 37.2 MB / 6 files.

Tests: 15 new, in `platform::duplicates::tests`. They port rf-win's tests, plus four more: a named pipe is never opened, `modified` is a FILETIME, a symbolic link is not the file it points to for `unchanged()`, and the Linux protected folders and trash folders.

```
cargo test -p rf-linux        # 117 passed
cargo clippy -p rf-linux      # nothing in the new file
cargo build --profile fast -p rf-app --bin rustyfiles   # Linux, builds
```

Screenshots: the groups found, and the tab after the copies were moved.

**What I did not try**

- Wayland, a spinning disk (where the search uses one reader) and a large real folder. The test folder was small.
- Ticking a protected file by hand: that is rf-app's code, unchanged, and the protected rule itself is covered by the tests.
- No Windows build: the file is compiled only on Linux.
