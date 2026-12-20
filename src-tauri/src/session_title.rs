//! One-line session titles (RULE-01).

pub const UNTITLED: &str = "(untitled)";
const MAX_CHARS: usize = 80;

pub(crate) fn one_line(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= MAX_CHARS {
        return collapsed;
    }
    let mut cut: String = collapsed.chars().take(MAX_CHARS - 1).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_multiline_text_becomes_one_short_line() {
        let got = one_line(&format!("  {}\n\n\t{}  ", "a".repeat(50), "b".repeat(150)));
        assert!(got.starts_with(&format!("{} bbb", "a".repeat(50))), "{got}");
        assert_eq!(got.chars().count(), 80);
        assert!(got.ends_with('…'));
    }

    #[test]
    fn vietnamese_text_truncates_on_char_boundary() {
        let got = one_line(&"ứng dụng quản lý đồng thời nhiều phiên làm việc ".repeat(5));
        assert_eq!(got.chars().count(), 80);
        assert!(got.ends_with('…'));
        assert!(got.starts_with("ứng dụng"));
    }
}
