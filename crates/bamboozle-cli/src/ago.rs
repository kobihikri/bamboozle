//! How long ago a moment was, in words. The system tells no time zone, so a
//! clock time would be somebody else's.

const LATELY: &str = "just now";
/// Each unit with its length in seconds, the longest first.
const UNITS: [(&str, u64); 3] = [("day", 86_400), ("hour", 3_600), ("minute", 60)];

/// How long before `now` this moment was, in its largest whole unit.
pub(crate) fn ago(now: u64, then: u64) -> String {
    let since = now.saturating_sub(then);
    let unit = UNITS.iter().find(|(_, long)| since >= *long);
    unit.map_or(LATELY.to_string(), |(name, long)| {
        let count = since / long;
        let many = ["s", ""][usize::from(count == u64::from(true))];
        format!("{count} {name}{many} ago")
    })
}
