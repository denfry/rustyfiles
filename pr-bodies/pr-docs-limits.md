**What was wrong** (link the issue)

The SQLite preview reads the table schemas and row lengths from the file and trusts them. Two damaged files could make it misbehave:

- A `CREATE TABLE` statement whose last `)` comes before its first `(` (for example `CREATE TABLE t) (a`) made `columns()` slice `sql[open + 1..close]` backwards. That panic aborts the preview process, because the release profile uses `panic = "abort"`. The main window stays open.
- A row whose length claims gigabytes, with an overflow chain that loops back to the same page, was read until the 20,000-page budget ran out. With 64 KB pages that is up to 1.3 GB of memory for a single row.

I found both while reading this code for the Linux document preview (#3798). The code is shared, so Windows has them too.

**What this changes**

- `columns()` ends the column list at the last `)` only when that `)` comes after the first `(`. Otherwise the list runs to the end of the statement, as it already did when there was no `)` at all.
- `Db::payload()` reads at most 1 MB of a row (`MAX_PAYLOAD`). The preview shows only the start of each value, and `record()` already turns a value that runs past the end of the payload into "missing". The on-page part is still worked out from the real length, so the layout of the cell is unchanged.

I also checked the third suspicious spot, the 64 MB check in `zip_text`, which looks at the size the archive declares. zip 9.9, the version in `Cargo.lock`, fails a read once the output grows past that declared size (`Crc32Reader` with `size_limit`). So a member that lies about its size cannot get past the check, and I left that code as it is.

**How I tried it** (Windows version, the steps; a screenshot, or a short GIF for anything that moves. Please try it yourself if you can: a change we have seen working is merged sooner.)

Windows 10 (19045):

```
cargo test -p rf-win --lib docs    # 11 passed
cargo clippy -p rf-win             # nothing on the changed lines
```

New tests: `variable_length_integers_and_columns` now also checks `)(`-ordered statements. `a_looping_overflow_chain_reads_a_bounded_amount` builds a two-page file whose overflow page points to itself and asks for a 1 TB row: it gets 1 MB back after about 2,000 page reads. To make sure the tests catch the bugs, I put the old two lines back. Both tests failed: the first panicked at the slice, and the second used up the whole page budget and returned an error.

**What I did not try**

I didn't open a damaged database in the running app. The tests call the same functions the preview calls.
