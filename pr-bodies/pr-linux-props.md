**What was wrong** (link the issue)

On Linux the preview pane showed only the type, size and dates of a picture or a recording. `rf_linux::props::media_props` was a stub that returned nothing, so the details rf-win gets from the Windows property system (dimensions, camera, date taken, duration, sample rate) never appeared. The same function also feeds the hover card and DirectLook's player. Linux port tracking: #3204.

**What this changes**

Linux has no property system to ask, so `crates/rf-linux/src/platform/props.rs` reads the details from the file's own header. It uses the labels rf-win uses, so rf-app needed no change and no new texts:

- Pictures, through the `image` crate rf-linux already depends on: dimensions, bit depth (as stored, so a palette PNG shows 8), and from EXIF the camera model and the date taken. Explorer uses the same two tags: Model and DateTimeOriginal. EXIF keeps no time zone, so the date taken is shown as written in the file.
- MP4/MOV and MKV/WebM: the length, from rf-core's existing header reader (`media_duration`).
- MP3: the length from the Xing/Info or VBRI note of a VBR file, otherwise from the bit rate and the size. Also the sample rate and the channels.
- FLAC (STREAMINFO) and WAV (`fmt ` and `data` chunks): the length, the sample rate and the channels. An ID3 tag in front of a FLAC or an MP3 is skipped.

Only the start of a file is read: at most 64 KB for an MP3, a few hundred bytes for the rest. The file is opened once with `O_NONBLOCK` and read only if it is a regular file. A named pipe called `song.mp3` would otherwise hold the preview's thread until something wrote to it. Lengths are written like Explorer writes them (`00:03:25`), sample rates as `44.1 kHz`. `editable`/`set_editable` move into the same file unchanged: editing these fields is still not offered on Linux.

**How I tried it** (Windows version, the steps; a screenshot, or a short GIF for anything that moves. Please try it yourself if you can: a change we have seen working is merged sooner.)

On Ubuntu 25.04 (x86_64), with an optimized build, a separate config dir and `RUSTYFILES_MULTI_INSTANCE=1`, on an X11 display, I selected each file and read the preview pane:

- Ubuntu's `Atlantic_wave_by_gulfie.png`: 3840 × 2160, bit depth 24.
- A JPEG with an EXIF note: 1200 × 800, 24, camera Pixel 8, date taken 2024-05-01 14:32.
- ALSA's `Front_Center.wav`: 00:00:01, 48 kHz, 1 channel. It is 137,134 bytes of 16-bit mono, so 1.43 s.
- A 90-second constant-rate MP3: 00:01:30, 44.1 kHz, 2 channels.

```
cargo test -p rf-linux        # 100 passed, 9 of them new
cargo clippy -p rf-linux      # nothing in the new file
```

New tests: picture size and bit depth (a PNG written in the test); camera and date in both byte orders, plus every truncation of the note without a panic; a WAV with a chunk before its sound; a FLAC after an ID3 tag; a constant-rate MP3 and one with a Xing note; files that are none of these give nothing; a named pipe returns at once.

Screenshots: the JPEG and the MP3 in the preview pane.

**What I did not try**

- The hover card. On my test display (Xvfb) it did not open at all, so I could only check the preview pane.
- Real MP4/MKV files. That path is rf-core's reader, already used for the status bar's duration.
- A video's resolution and frame rate, music tags (title, artist, album) and other formats (OGG, M4A tags, AVI, HEIC, camera RAW): they still show nothing on Linux.
- Wayland.
