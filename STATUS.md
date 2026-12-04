# `tailspin` Fork Synopsis: Preprocessing (`--decolor` & Timestamp Conversion)

## Summary of Changes

* **`Cargo.toml`**
  * Added `chrono = "0.4"` and `regex = "1"` under `[dependencies]`.
* **`src/preprocess.rs` (New Module)**
  * Added `preprocess_line(line, strip_color, fmt)` returning `Cow<'a, str>` for zero-allocation passthrough when preprocessing is inactive.
  * **ANSI Stripping (`ANSI_RE`):** Strips ECMA-48 CSI escape sequences (`\x1b\[[0-9;?]*[ -/]*[@-~]`) before timestamp matching and syntax highlighting so pre-colored logs don't mangle `tspin` output.
  * **Timestamp Conversion (`ISO_RE`):** Matches the **first** RFC3339 / ISO-8601 timestamp on each line (`ISO_RE.replace`) and converts it to local system time via `chrono::Local`.
* **`src/cli/mod.rs`**
  * Added `--decolor` CLI flag (backed by `TSPIN_STRIP_COLOR` env var) and wired `strip_color: bool` into `FullConfig`.
* **`src/main.rs`**
  * Added `static STAMP_FMT: LazyLock<Option<String>>` reading `TSPIN_STAMP_FMT` once at startup.
  * Threaded `strip_color` from `main()` -> `run_to_stdout` / `run_with_pager` -> `process_stream` -> `write_lines`.
  * Called `preprocess::preprocess_line(&line, strip_color, STAMP_FMT.as_deref())` per line inside Rayon's `par_iter()` right before `LOCAL_HIGHLIGHTER.apply(...)`.

---

## Current Usage

### Environment Variables & Flags
* **`--decolor`** (or `TSPIN_STRIP_COLOR=true`): Strips existing ANSI color codes from incoming log streams before `tspin` highlights them.
* **`TSPIN_STAMP_FMT="<strftime>"`**: Enables conversion of the first ISO-8601 timestamp per line into local time using standard `strftime` specifiers.
* **`TZ="<Region/City>"`** *(optional)*: Overrides target timezone if the host/container is set to UTC (e.g., `TZ=America/New_York`).

### Examples
```bash
# Strip incoming container colors and convert UTC ISO timestamps to local time
dlogs geometrikks 2>&1 | tail -f | TSPIN_STAMP_FMT="%Y-%m-%d %H:%M:%S %Z" tspin --decolor

# With milliseconds
dlogs geometrikks 2>&1 | tail -f | TSPIN_STAMP_FMT="%Y-%m-%d %H:%M:%S%.3f %Z" tspin --decolor

# Strip incoming colors only (no timestamp conversion)
dlogs geometrikks 2>&1 | tspin --decolor
```

### Shell Defaults (`~/.bashrc` / `~/.zshrc`)
```bash
export TSPIN_STAMP_FMT="%Y-%m-%d %H:%M:%S %Z"
```

---

## Future Development Roadmap

1. **Broader Timestamp Format Support (GNU `date -d` style)**
   * Swap `DateTime::parse_from_rfc3339` in `src/preprocess.rs` for the `dateparser` crate (`dateparser::parse_with_timezone(raw, &Local)`) or `jiff` to handle non-ISO formats:
     * 12-hour / 24-hour bare times (`7:51PM`, `19:51:00`)
     * Syslog timestamps (`Dec 01 19:51:00`)
     * 10-digit / 13-digit Unix epoch timestamps
     * Space-separated date/times without timezone offsets (`2026-12-01 19:51:00`)
2. **CLI Flag & Config File Parity for Timestamp Format**
   * Add `--stamp <FORMAT>` to `src/cli/mod.rs` (overriding `TSPIN_STAMP_FMT`) and optional `stamp_fmt` / `decolor` keys in `tailspin`'s `config.toml` parser.
3. **Cleanup**
   * Remove commented-out legacy `write_lines` blocks in `src/main.rs`.
