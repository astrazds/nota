use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownCommand {
    Bold,
    Italic,
    Heading,
    BulletList,
    Link,
    Strikethrough,
    TaskList,
    Table,
}

/// Where a command puts its Markdown.
enum Markup {
    /// Around the selection.
    Wrap(&'static str, &'static str),
    /// At the start of the line that holds the selection start.
    FirstLine(&'static str),
    /// At the start of every selected line.
    EachLine(&'static str),
}

impl MarkdownCommand {
    fn markup(self) -> Markup {
        match self {
            Self::Bold => Markup::Wrap("**", "**"),
            Self::Italic => Markup::Wrap("*", "*"),
            Self::Heading => Markup::FirstLine("## "),
            Self::BulletList => Markup::EachLine("- "),
            Self::Link => Markup::Wrap("[", "](https://example.com)"),
            Self::Strikethrough => Markup::Wrap("~~", "~~"),
            Self::TaskList => Markup::EachLine("- [ ] "),
            Self::Table => Markup::Wrap(
                "\n| Column 1 | Column 2 |\n| --- | --- |\n| Value 1 | Value 2 |\n",
                "",
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteSelection {
    start: usize,
    end: usize,
}

impl ByteSelection {
    pub fn new(content: &str, start: usize, end: usize) -> Option<Self> {
        if start <= content.len()
            && end <= content.len()
            && content.is_char_boundary(start)
            && content.is_char_boundary(end)
        {
            Some(Self { start, end })
        } else {
            None
        }
    }

    fn ordered(self) -> (usize, usize) {
        if self.start <= self.end {
            (self.start, self.end)
        } else {
            (self.end, self.start)
        }
    }
}

/// One text replacement. Ranges are UTF-8 byte offsets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattingResult {
    /// The range of the original content that `replacement` replaces.
    pub replaced: Range<usize>,
    pub replacement: String,
    /// The selection in the formatted content.
    pub selection: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkdownCheatsheetSection {
    pub title: &'static str,
    pub items: &'static [&'static str],
}

pub const MARKDOWN_CHEATSHEET_SECTIONS: &[MarkdownCheatsheetSection] = &[
    MarkdownCheatsheetSection {
        title: "Headings",
        items: &["# Heading 1", "## Heading 2", "### Heading 3"],
    },
    MarkdownCheatsheetSection {
        title: "Emphasis",
        items: &["**bold**", "*italic*", "~~strikethrough~~"],
    },
    MarkdownCheatsheetSection {
        title: "Lists",
        items: &["- Unordered item", "1. Ordered item", "- [ ] Task"],
    },
    MarkdownCheatsheetSection {
        title: "Links & code",
        items: &[
            "[Link text](https://example.com)",
            "`inline code`",
            "```\ncode block\n```",
        ],
    },
];

pub fn apply_markdown_command(
    content: &str,
    selection: ByteSelection,
    command: MarkdownCommand,
) -> FormattingResult {
    let (start, end) = selection.ordered();
    match command.markup() {
        Markup::Wrap(prefix, suffix) => {
            let replacement = format!("{prefix}{}{suffix}", &content[start..end]);
            let caret = start + replacement.len();
            FormattingResult {
                replaced: start..end,
                replacement,
                selection: caret..caret,
            }
        }
        Markup::FirstLine(marker) => mark_lines(content, start, end, start, marker),
        Markup::EachLine(marker) => mark_lines(content, start, end, end, marker),
    }
}

/// Puts `marker` at the start of each line from the one holding `start` to the one holding
/// `last`, and keeps the selection `start..end` on the same characters.
fn mark_lines(
    content: &str,
    start: usize,
    end: usize,
    last: usize,
    marker: &str,
) -> FormattingResult {
    let first_line = content[..start]
        .rfind('\n')
        .map_or(0, |newline| newline + 1);
    // A selection that ends where a line begins does not select that line.
    let last = if last > start && content[..last].ends_with('\n') {
        last - 1
    } else {
        last
    };
    let line_starts = std::iter::once(first_line).chain(
        content[first_line..last]
            .match_indices('\n')
            .map(|(newline, _)| first_line + newline + 1),
    );
    let several_lines = content[first_line..last].contains('\n');
    let mut replacement = String::with_capacity(end - first_line + marker.len());
    let mut copied = first_line;
    let mut start_shift = 0;
    for line_start in line_starts {
        let line = &content[line_start..];
        let blank = line.is_empty() || line.starts_with('\n') || line.starts_with("\r\n");
        if line.starts_with(marker) || (several_lines && blank) {
            continue;
        }
        replacement.push_str(&content[copied..line_start]);
        replacement.push_str(marker);
        copied = line_start;
        if line_start <= start {
            start_shift = marker.len();
        }
    }
    replacement.push_str(&content[copied..end]);
    let new_end = first_line + replacement.len();
    FormattingResult {
        replaced: first_line..end,
        replacement,
        selection: start + start_shift..new_end,
    }
}

#[cfg(test)]
mod cheatsheet_tests {
    use super::*;

    #[test]
    fn markdown_cheatsheet_includes_shared_syntax_sections() {
        let titles: Vec<&str> = MARKDOWN_CHEATSHEET_SECTIONS
            .iter()
            .map(|section| section.title)
            .collect();
        assert!(titles.contains(&"Emphasis"));
        assert!(
            MARKDOWN_CHEATSHEET_SECTIONS
                .iter()
                .flat_map(|section| section.items.iter().copied())
                .any(|item| item == "**bold**")
        );
        assert!(
            MARKDOWN_CHEATSHEET_SECTIONS
                .iter()
                .flat_map(|section| section.items.iter().copied())
                .any(|item| item == "- [ ] Task")
        );
    }
}

pub fn format_text(content: &str, start: usize, end: usize, prefix: &str, suffix: &str) -> String {
    let start = clamp_to_char_boundary(content, start);
    let end = clamp_to_char_boundary(content, end);
    let (start, end) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };

    let mut result = String::with_capacity(content.len() + prefix.len() + suffix.len());
    result.push_str(&content[..start]);
    result.push_str(prefix);
    result.push_str(&content[start..end]);
    result.push_str(suffix);
    result.push_str(&content[end..]);
    result
}

fn clamp_to_char_boundary(content: &str, index: usize) -> usize {
    let mut clamped = index.min(content.len());
    while clamped > 0 && !content.is_char_boundary(clamped) {
        clamped -= 1;
    }
    clamped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_requires_a_valid_utf8_byte_range() {
        assert!(ByteSelection::new("A😀B", 1, 5).is_some());
        assert!(ByteSelection::new("A😀B", 2, 5).is_none());
    }

    /// The formatted body and the selection in it.
    fn format(
        content: &str,
        start: usize,
        end: usize,
        command: MarkdownCommand,
    ) -> (String, Range<usize>) {
        let selection = ByteSelection::new(content, start, end).unwrap();
        let result = apply_markdown_command(content, selection, command);
        let mut body = content.to_string();
        body.replace_range(result.replaced, &result.replacement);
        (body, result.selection)
    }

    #[test]
    fn formatting_unicode_returns_a_byte_caret() {
        assert_eq!(
            format("A😀B", 1, 5, MarkdownCommand::Bold),
            ("A**😀**B".to_string(), 9..9)
        );
    }

    #[test]
    fn line_formats_mark_the_start_of_the_caret_line_and_keep_the_caret_on_its_character() {
        let content = "Before\nhéllo wörld\nAfter";
        let caret = content.find("wörld").unwrap();
        for (command, expected) in [
            (MarkdownCommand::Heading, "Before\n## héllo wörld\nAfter"),
            (MarkdownCommand::BulletList, "Before\n- héllo wörld\nAfter"),
            (
                MarkdownCommand::TaskList,
                "Before\n- [ ] héllo wörld\nAfter",
            ),
        ] {
            let (body, selection) = format(content, caret, caret, command);
            assert_eq!(body, expected);
            assert!(selection.is_empty());
            assert_eq!(&body[selection.start..], "wörld\nAfter");
        }
    }

    #[test]
    fn line_formats_leave_the_caret_after_the_marker_on_an_empty_line() {
        assert_eq!(
            format("", 0, 0, MarkdownCommand::TaskList),
            ("- [ ] ".to_string(), 6..6)
        );
        assert_eq!(
            format("a\n", 2, 2, MarkdownCommand::BulletList),
            ("a\n- ".to_string(), 4..4)
        );
    }

    #[test]
    fn list_formats_mark_every_selected_line_and_heading_marks_the_first() {
        let content = "intro\nfirst ö\n\nsecond 😀\nlast";
        let start = content.find("rst").unwrap();
        let end = content.find("ond").unwrap();
        for (command, expected) in [
            (
                MarkdownCommand::BulletList,
                "intro\n- first ö\n\n- second 😀\nlast",
            ),
            (
                MarkdownCommand::TaskList,
                "intro\n- [ ] first ö\n\n- [ ] second 😀\nlast",
            ),
            (
                MarkdownCommand::Heading,
                "intro\n## first ö\n\nsecond 😀\nlast",
            ),
        ] {
            let (body, selection) = format(content, end, start, command);
            assert_eq!(body, expected);
            assert!(body[selection].starts_with("rst ö\n"));
        }
    }

    #[test]
    fn a_selection_ending_at_a_line_start_leaves_that_line_alone() {
        let content = "one\ntwo\nthree";
        let end = content.find("three").unwrap();
        assert_eq!(
            format(content, 0, end, MarkdownCommand::BulletList).0,
            "- one\n- two\nthree"
        );
    }

    #[test]
    fn a_blank_line_with_a_windows_line_ending_gets_no_list_marker() {
        let content = "a\r\n\r\nb";
        assert_eq!(
            format(content, 0, content.len(), MarkdownCommand::BulletList).0,
            "- a\r\n\r\n- b"
        );
    }

    #[test]
    fn line_formats_do_not_double_an_existing_marker() {
        for (command, content) in [
            (MarkdownCommand::Heading, "## Tïtle"),
            (MarkdownCommand::BulletList, "- itém"),
            (MarkdownCommand::TaskList, "- [ ] tâsk"),
        ] {
            let caret = content.len();
            assert_eq!(
                format(content, caret, caret, command),
                (content.to_string(), caret..caret)
            );
        }
        assert_eq!(
            format("- a\nb", 0, 5, MarkdownCommand::BulletList).0,
            "- a\n- b"
        );
    }

    #[test]
    fn focus_commands_format_reversed_unicode_selection_and_leave_surrounding_text() {
        let content = "Before\n日本😀\nAfter";
        for (command, expected, selected) in [
            (
                MarkdownCommand::Heading,
                "Before\n## 日本😀\nAfter",
                "日本😀",
            ),
            (
                MarkdownCommand::BulletList,
                "Before\n- 日本😀\nAfter",
                "日本😀",
            ),
            (
                MarkdownCommand::Link,
                "Before\n[日本😀](https://example.com)\nAfter",
                "",
            ),
        ] {
            let (body, selection) = format(content, 17, 7, command);
            assert_eq!(body, expected);
            assert_eq!(&body[selection.clone()], selected);
            assert_eq!(&body[selection.end..], "\nAfter");
        }
    }
}
