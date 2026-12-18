**What was wrong** (link the issue)

On Linux, Show disk usage opened an empty tab. `rf_linux::diskusage::DiskTree` was a stand-in left from the first build fixes: it never walked anything, so the list, the treemap and the totals had no data. Linux port tracking: #3204.

**What this changes**

The stub becomes a real walker in `crates/rf-linux/src/platform/diskusage.rs`. It builds the same tree as rf-win's: the same struct of arrays, one run of ids per directory, totals worked out in one backwards pass, the same `DiskTree` / `DiskScan` API. rf-app doesn't change.

- A few threads list folders with `read_dir` and `lstat`. Each one lowers its own nice value to 10, standing in for Windows' below-normal threads. rf-linux has no rayon, so the threads share a small queue instead of adding a dependency.
- What gets counted matches the Linux folder sizes column: symbolic links are neither counted nor followed, folders that can't be read are skipped and their number is shown, and a file with hard links counts under each name.
- The walk doesn't leave the file system it starts on, the same as `du -x`. Disk usage of `/` would otherwise go into `/proc` (`/proc/kcore` reports about 128 TB), `/sys`, `/run` and every disk mounted below. To see a mounted disk, open its own disk usage.
- Size on disk is `st_blocks * 512`, so sparse files and compressed ones show what they actually use.
- Names stay as raw bytes. A name that isn't UTF-8 is shown as U+FFFD, but `path()` and `find()` still use the real bytes. `find()` compares names exactly, because on Linux `a` and `A` are different files.

The Duplicates tab is still a stub on Linux. It works from this tree and needs its own change.

**How I tried it** (Windows version, the steps; a screenshot, or a short GIF for anything that moves. Please try it yourself if you can: a change we have seen working is merged sooner.)

On Ubuntu 25.04 (x86_64), with an optimized build (`--profile fast`), a separate config dir and `RUSTYFILES_MULTI_INSTANCE=1`, running on an X11 display:

- Right-clicked inside `~/dev` and chose Show disk usage. I got 202,366 files, which is what `find -xdev` counts. The total was 48.3 GB (binary units, as on Windows), and `du -sb -l` gives 51,912,420,216 bytes, the same number. Size on disk showed 48.9 GB. `du -sB1 -l` gives a little more, because it also counts the folders' own blocks, which the Windows tree leaves out as well.
- Right-clicked the root drive in the sidebar and chose Show disk usage. `/` was done in under 3 seconds (warm cache): 8.50 GB in 170,988 files, and 58 folders could not be read without root. `/proc`, `/sys`, `/dev`, `/run`, the separate `/home` partition and the snap squashfs mounts were not walked.

Tests (11 new, in `platform::diskusage::tests`): totals and progress, links, a sparse file, a name that isn't UTF-8, names differing only in case, removing an entry, an unreadable folder, cancelling, a missing folder, `/proc` not being queued from `/`, and the background scan.

```
cargo test -p rf-linux        # 102 passed
cargo clippy -p rf-linux      # nothing in the new file
cargo build -p rf-app --bin rustyfiles   # Linux, builds
```

Screenshots: Disk usage of `~/dev` and of `/`.

**What I did not try**

- Wayland: I only ran it on X11. The change has no drawing code, though.
- A cold cache on a spinning disk. The laptop has an SSD and the folders had been read just before.
- Running as root, which would read the 58 folders.
- No Windows build: the file is compiled only on Linux (`rf-linux` is `#![cfg(target_os = "linux")]`).
