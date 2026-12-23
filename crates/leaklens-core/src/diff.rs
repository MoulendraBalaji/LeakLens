//! Unified git-diff parser extracting added lines only with file/line mapping.

/// One added line extracted from a unified diff (line content is transient).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddedLine {
    /// Target file path from `+++ b/...`.
    pub file: String,
    /// 1-based line number in the new file.
    pub line_number: usize,
    /// Raw added text without the leading `+`.
    pub text: String,
}

/// Parses a unified diff and returns only added lines (`+`), bounded by `max_bytes`.
pub fn parse_added_lines(diff: &str, max_bytes: usize) -> Vec<AddedLine> {
    let mut out = Vec::new();
    let mut current_file = String::new();
    let mut next_line = 0_usize;
    let mut seen = 0_usize;

    for raw in diff.lines() {
        seen = seen.saturating_add(raw.len());
        if seen > max_bytes {
            break;
        }
        if let Some(path) = raw.strip_prefix("+++ b/") {
            current_file = path.trim().to_string();
            continue;
        }
        if raw.starts_with("+++ ") || raw.starts_with("--- ") {
            continue;
        }
        if let Some(rest) = raw.strip_prefix("@@ ") {
            if let Some(plus_part) = rest.split_whitespace().find(|p| p.starts_with('+')) {
                let start_str = plus_part
                    .trim_start_matches('+')
                    .split(',')
                    .next()
                    .unwrap_or("1");
                next_line = start_str.parse::<usize>().unwrap_or(1);
            }
            continue;
        }
        if let Some(added) = raw.strip_prefix('+') {
            out.push(AddedLine {
                file: current_file.clone(),
                line_number: next_line,
                text: added.to_string(),
            });
            next_line = next_line.saturating_add(1);
        } else if !raw.starts_with('-') {
            next_line = next_line.saturating_add(1);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::parse_added_lines;

    #[test]
    fn extracts_only_added_lines_with_mapping() {
        let diff = "\
--- a/.env
+++ b/.env
@@ -1,3 +1,4 @@
 KEEP=1
-OLD_KEY=removed
+NEW_KEY=added
+SECOND=2
 TAIL=3
";
        let added = parse_added_lines(diff, 4096);
        assert_eq!(added.len(), 2);
        assert_eq!(added[0].file, ".env");
        assert_eq!(added[0].line_number, 2);
        assert_eq!(added[0].text, "NEW_KEY=added");
        assert_eq!(added[1].line_number, 3);
    }

    #[test]
    fn respects_max_bytes_bound() {
        let diff = "+++ b/a.txt\n@@ -1 +1 @@\n+line1\n+line2\n+line3\n";
        let added = parse_added_lines(diff, 28);
        assert!(added.len() <= 2);
    }
}
