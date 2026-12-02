use chrono::{DateTime, Local};
use regex::{Captures, Regex};
use std::borrow::Cow;
use std::sync::LazyLock;

static ANSI_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]").unwrap());

static ISO_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})")
        .unwrap()
});

pub fn preprocess_line<'a>(line: &'a str, strip_color: bool, fmt: Option<&str>) -> Cow<'a, str> {
    let cleaned: Cow<'a, str> = if strip_color {
        ANSI_RE.replace_all(line, "")
    } else {
        Cow::Borrowed(line)
    };

    let Some(fmt) = fmt else {
        return cleaned;
    };

    match ISO_RE.replace(&cleaned, |caps: &Captures| {
        let raw = &caps[0];
        DateTime::parse_from_rfc3339(raw)
            .map(|dt| dt.with_timezone(&Local).format(fmt).to_string())
            .unwrap_or_else(|_| raw.to_string())
    }) {
        Cow::Borrowed(_) => cleaned,
        Cow::Owned(s) => Cow::Owned(s),
    }
}
