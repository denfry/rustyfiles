**What was wrong** (link the issue)

On Linux, pressing Space on a Word, Excel, PowerPoint, OpenDocument, RTF, HTML or SQLite file opened the hex view. `rf_linux::docs` was a stand-in whose `kind_of` never recognised a document, so the document viewer never took one. Linux port tracking: #3204.

**What this changes**

- rf-win's `docs` module calls no Windows API except in one place, so rf-linux now compiles that same source with `#[path = "../../rf-win/src/docs/mod.rs"]` instead of keeping a second copy. A fix to the document readers then lands on both systems.
- The one Windows call is the Xpress Huffman decompressor in ntdll, used for compressed prefetch files (Windows 8 and later). That `extern` block and its function are now `#[cfg(windows)]`. On other systems `prefetch_bytes` refuses a compressed prefetch file with the existing "Prefetch dosyası açılamadı" text, which can only come up on a mounted Windows partition. An uncompressed one still shows. Nothing changes on Windows.
- rf-linux's `tr` module was a stub that returned texts unchanged, so the documents' error messages would have reached an English or Italian user in Turkish. It now re-exports `rf_core::tr`, whose translator rf-app already sets (#1225).
- rf-linux depends on `zip`, `roxmltree` and `encoding_rs`, at the same versions rf-win uses. The tree already has them, so `Cargo.lock` only gains three dependency lines under rf-linux.

**How I tried it** (Windows version, the steps; a screenshot, or a short GIF for anything that moves. Please try it yourself if you can: a change we have seen working is merged sooner.)

On Ubuntu 25.04 (x86_64), with an optimized build of `rustyfiles` and `directlook`, a separate config dir and `RUSTYFILES_MULTI_INSTANCE=1`, on an X11 display. I made a .docx and an .odt from the same HTML page with LibreOffice, an .xlsx from a CSV, and a small SQLite database with Python. I selected each one and pressed Space:
- docx: the heading, the paragraph, the two-item list and the table.
- xlsx: the sheet as a table.
- SQLite: "SQLite · 1 tables · 2 pages · 4096 bytes per page" and the `items` table, in English, which shows the translator works.
- odt: the text, with no structure, the same as the shared reader gives on Windows.

Tests:
```
cargo test -p rf-linux        # 101 passed on Linux, including the 10 docs tests now built there
cargo test -p rf-win --lib docs   # 10 passed on Windows 10 (19045)
cargo clippy -p rf-linux      # nothing new
```
New test: `without_windows_a_compressed_prefetch_file_is_refused` (built everywhere except Windows).

Screenshots: docx, xlsx and SQLite in the preview.

**What I did not try**

- PowerPoint, RTF, crash dumps and prefetch files on a real window. The tests cover them.
- Wayland. The change has no drawing code.
- A full Windows run of the app. On Windows only `#[cfg(windows)]` attributes changed, and `cargo check -p rf-win` and the docs tests pass.
