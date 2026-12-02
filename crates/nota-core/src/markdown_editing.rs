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
    FirstLine(LineMarker),
    /// At the start of every selected line.
    EachLine(LineMarker),
}

/// The Markdown that opens a line after its indentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineMarker {
    Heading,
    Bullet,
    Task,
}

impl LineMarker {
    fn text(self) -> &'static str {
        match self {
            Self::Heading => "## ",
            Self::Bullet => "- ",
            Self::Task => "- [ ] ",
        }
    }

    /// How many bytes after the indentation writing `self` replaces, or `None` when the line
    /// keeps its start.
    fn replaced_len(self, existing: LineStart) -> Option<usize> {
        match (self, existing) {
            (_, LineStart::Text) => Some(0),
            (_, LineStart::ThematicBreak) => None,
            (Self::Heading, LineStart::Marker(Self::Heading, len)) => Some(len),
            (Self::Bullet, LineStart::Marker(Self::Task, len))
            | (Self::Task, LineStart::Marker(Self::Bullet, len)) => Some(len),
            (Self::Heading, LineStart::Marker(Self::Bullet | Self::Task, _))
            | (Self::Bullet | Self::Task, LineStart::Marker(Self::Heading, _))
            | (Self::Bullet, LineStart::Marker(Self::Bullet, _))
            | (Self::Task, LineStart::Marker(Self::Task, _)) => None,
        }
    }
}

/// What a line holds after its indentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineStart {
    /// A marker and its byte length, separating space included.
    Marker(LineMarker, usize),
    /// A run such as `---` or `* * *` that draws a horizontal rule.
    ThematicBreak,
    Text,
}

/// Splits the start of `line` into its indentation length and what follows it.
fn parse_line_prefix(line: &str) -> (usize, LineStart) {
    let line = line.split(['\r', '\n']).next().unwrap_or_default();
    let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
    let rest = &line[indent..];
    // A marker ends at a space, a tab, or the end of the line.
    let ends_marker = |after: &str| after.is_empty() || after.starts_with([' ', '\t']);
    let spaced = |len: usize| len + usize::from(rest[len..].starts_with([' ', '\t']));
    let hashes = rest.len() - rest.trim_start_matches('#').len();
    let start = if is_thematic_break(&line[..indent], rest) {
        LineStart::ThematicBreak
    } else if (1..=6).contains(&hashes) && ends_marker(&rest[hashes..]) {
        LineStart::Marker(LineMarker::Heading, spaced(hashes))
    } else if rest.starts_with(['-', '*', '+']) && ends_marker(&rest[1..]) {
        let bullet = spaced(1);
        let after = &rest[bullet..];
        if ["[ ]", "[x]", "[X]"]
            .iter()
            .any(|box_| after.starts_with(box_))
            && ends_marker(&after[3..])
        {
            LineStart::Marker(LineMarker::Task, spaced(bullet + 3))
        } else {
            LineStart::Marker(LineMarker::Bullet, bullet)
        }
    } else {
        LineStart::Text
    };
    (indent, start)
}

/// A CommonMark thematic break: at most three spaces of indentation, then three or more of one
/// of `-`, `*`, `_`, with only spaces or tabs between and after them.
fn is_thematic_break(indent: &str, rest: &str) -> bool {
    let Some(mark) = rest.chars().next().filter(|c| matches!(c, '-' | '*' | '_')) else {
        return false;
    };
    indent.len() <= 3
        && !indent.contains('\t')
        && rest.chars().all(|c| c == mark || c == ' ' || c == '\t')
        && rest.matches(mark).count() >= 3
}

impl MarkdownCommand {
    fn markup(self) -> Markup {
        match self {
            Self::Bold => Markup::Wrap("**", "**"),
            Self::Italic => Markup::Wrap("*", "*"),
            Self::Heading => Markup::FirstLine(LineMarker::Heading),
            Self::BulletList => Markup::EachLine(LineMarker::Bullet),
            Self::Link => Markup::Wrap("[", "](https://example.com)"),
            Self::Strikethrough => Markup::Wrap("~~", "~~"),
            Self::TaskList => Markup::EachLine(LineMarker::Task),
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

/// Writes `marker` after the indentation of each line from the one holding `start` to the one
/// holding `last`, in place of an existing marker it replaces, and keeps the selection
/// `start..end` on the same characters.
fn mark_lines(
    content: &str,
    start: usize,
    end: usize,
    last: usize,
    marker: LineMarker,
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
    let text = marker.text();
    let mut replacement = String::with_capacity(end - first_line + text.len());
    let mut copied = first_line;
    // The replaced marker ranges, in order.
    let mut edits = Vec::new();
    for line_start in line_starts {
        let line = &content[line_start..];
        let blank = line.is_empty() || line.starts_with('\n') || line.starts_with("\r\n");
        if several_lines && blank {
            continue;
        }
        let (indent, existing) = parse_line_prefix(line);
        let Some(old_len) = marker.replaced_len(existing) else {
            continue;
        };
        let at = line_start + indent;
        replacement.push_str(&content[copied..at]);
        replacement.push_str(text);
        copied = at + old_len;
        edits.push(at..copied);
    }
    // A selection end inside the last replaced marker still replaces the whole marker.
    let replaced_end = end.max(copied);
    replacement.push_str(&content[copied..replaced_end]);
    // A position inside a replaced marker has no character left, so it moves to the
    // marker start.
    let moved = |position: usize| {
        let (mut added, mut removed) = (0, 0);
        for edit in &edits {
            if position < edit.start {
                break;
            }
            if position < edit.end {
                return edit.start + added - removed;
            }
            added += text.len();
            removed += edit.len();
        }
        position + added - removed
    };
    FormattingResult {
        replaced: first_line..replaced_end,
        replacement,
        selection: moved(start)..moved(end),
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

    /// The line after `command` with the caret at the end, and the caret text.
    fn format_line(content: &str, command: MarkdownCommand) -> (String, String) {
        let (body, selection) = format(content, content.len(), content.len(), command);
        assert!(selection.is_empty());
        let after = body[selection.start..].to_string();
        (body, after)
    }

    #[test]
    fn a_marker_followed_by_a_tab_is_replaced_not_stacked() {
        assert_eq!(
            format_line("-\titém", MarkdownCommand::TaskList).0,
            "- [ ] itém"
        );
        assert_eq!(
            format_line("#\tTïtle", MarkdownCommand::Heading).0,
            "## Tïtle"
        );
    }

    #[test]
    fn heading_sets_any_heading_level_to_two() {
        for (content, expected) in [
            ("# Tïtle", "## Tïtle"),
            ("## Tïtle", "## Tïtle"),
            ("###### Tïtle", "## Tïtle"),
            ("  ### Tïtle", "  ## Tïtle"),
            ("\tplaïn", "\t## plaïn"),
        ] {
            assert_eq!(format_line(content, MarkdownCommand::Heading).0, expected);
        }
    }

    #[test]
    fn heading_leaves_a_list_line_alone() {
        for content in ["- itém", "  * itém", "+ [ ] tâsk", "- [x] dône"] {
            assert_eq!(
                format_line(content, MarkdownCommand::Heading).0,
                content,
                "{content}"
            );
        }
    }

    #[test]
    fn bullet_list_turns_a_task_into_a_bullet_and_leaves_a_bullet_alone() {
        for (content, expected) in [
            ("- [ ] tâsk", "- tâsk"),
            ("- [x] dône", "- dône"),
            ("  * [X] dône", "  - dône"),
            ("- itém", "- itém"),
            ("* itém", "* itém"),
            ("  + itém", "  + itém"),
            ("  plaïn", "  - plaïn"),
        ] {
            assert_eq!(
                format_line(content, MarkdownCommand::BulletList).0,
                expected
            );
        }
    }

    #[test]
    fn task_list_turns_a_bullet_into_a_task_and_leaves_a_task_alone() {
        for (content, expected) in [
            ("- itém", "- [ ] itém"),
            ("  + itém", "  - [ ] itém"),
            ("- [ ] tâsk", "- [ ] tâsk"),
            ("* [x] dône", "* [x] dône"),
            ("  - [X] dône", "  - [X] dône"),
            ("\tplaïn", "\t- [ ] plaïn"),
        ] {
            assert_eq!(format_line(content, MarkdownCommand::TaskList).0, expected);
        }
    }

    const LINE_FORMATS: [MarkdownCommand; 3] = [
        MarkdownCommand::Heading,
        MarkdownCommand::BulletList,
        MarkdownCommand::TaskList,
    ];

    #[test]
    fn line_formats_leave_a_thematic_break_alone() {
        for content in [
            "---",
            "- - -",
            "***",
            "* * *",
            "___",
            "_ _ _",
            " ---",
            "   -\t- -  ",
            "*****",
        ] {
            for command in LINE_FORMATS {
                assert_eq!(
                    format_line(content, command).0,
                    content,
                    "{command:?} on {content:?}"
                );
            }
        }
        for command in LINE_FORMATS {
            assert_eq!(
                format("- - -\r\nnëxt", 0, 0, command),
                ("- - -\r\nnëxt".to_string(), 0..0),
                "{command:?}"
            );
        }
    }

    #[test]
    fn a_line_that_only_looks_like_a_thematic_break_is_marked() {
        for (content, expected) in [
            ("--", "- [ ] --"),
            ("- - x", "- [ ] - x"),
            ("-- -x", "- [ ] -- -x"),
            ("-*-", "- [ ] -*-"),
            ("    ---", "    - [ ] ---"),
        ] {
            assert_eq!(format_line(content, MarkdownCommand::TaskList).0, expected);
        }
    }

    #[test]
    fn list_formats_leave_a_heading_line_alone() {
        for content in ["# Tïtle", "  ## Tïtle", "###### Tïtle", "#\tTïtle", "#"] {
            for command in [MarkdownCommand::BulletList, MarkdownCommand::TaskList] {
                assert_eq!(
                    format_line(content, command).0,
                    content,
                    "{command:?} on {content:?}"
                );
            }
        }
        assert_eq!(
            format_line("#hashtäg", MarkdownCommand::BulletList).0,
            "- #hashtäg"
        );
    }

    #[test]
    fn list_formats_skip_headings_and_breaks_in_a_mixed_windows_selection() {
        let content = "# Tïtle\r\nplaïn\r\n- - -\r\n* itém\r\n___";
        let start = content.find("ïtle").unwrap();
        for (command, expected) in [
            (
                MarkdownCommand::BulletList,
                "# Tïtle\r\n- plaïn\r\n- - -\r\n* itém\r\n___",
            ),
            (
                MarkdownCommand::TaskList,
                "# Tïtle\r\n- [ ] plaïn\r\n- - -\r\n- [ ] itém\r\n___",
            ),
        ] {
            let (body, selection) = format(content, start, content.len(), command);
            assert_eq!(body, expected);
            assert_eq!(selection, body.find("ïtle").unwrap()..body.len());
        }
    }

    #[test]
    fn a_selection_of_only_skipped_lines_changes_nothing() {
        // Heading marks only the first line, the break.
        let content = "---\r\n# Tïtle\r\n\r\n* * *";
        for command in LINE_FORMATS {
            let selection = ByteSelection::new(content, 1, content.len()).unwrap();
            let result = apply_markdown_command(content, selection, command);
            assert_eq!(
                result.replacement,
                &content[result.replaced.clone()],
                "{command:?}"
            );
            assert_eq!(result.selection, 1..content.len(), "{command:?}");
        }
    }

    #[test]
    fn list_formats_rewrite_each_line_of_a_mixed_windows_selection() {
        let content = "- [ ] Tâsk\r\n  * itém\r\nplaïn\r\n\r\n+ [x] dône";
        let start = content.find("âsk").unwrap();
        for (command, expected) in [
            (
                MarkdownCommand::BulletList,
                "- Tâsk\r\n  * itém\r\n- plaïn\r\n\r\n- dône",
            ),
            (
                MarkdownCommand::TaskList,
                "- [ ] Tâsk\r\n  - [ ] itém\r\n- [ ] plaïn\r\n\r\n+ [x] dône",
            ),
        ] {
            let (body, selection) = format(content, start, content.len(), command);
            assert_eq!(body, expected);
            assert!(body[selection.clone()].starts_with("âsk\r\n"));
            assert!(body[selection].ends_with("dône"));
        }
    }

    #[test]
    fn a_replaced_marker_keeps_the_caret_on_its_character() {
        let after_caret = |content: &str, caret: usize, command| {
            let (body, selection) = format(content, caret, caret, command);
            body[selection.start..].to_string()
        };
        let task = "- [ ] tâsk";
        assert_eq!(
            after_caret(task, task.find("âsk").unwrap(), MarkdownCommand::BulletList),
            "âsk"
        );
        let bullet = "- itém";
        assert_eq!(
            after_caret(
                bullet,
                bullet.find("tém").unwrap(),
                MarkdownCommand::TaskList
            ),
            "tém"
        );
        let heading = "### Tïtle";
        assert_eq!(
            after_caret(
                heading,
                heading.find("ïtle").unwrap(),
                MarkdownCommand::Heading
            ),
            "ïtle"
        );
    }

    #[test]
    fn a_caret_inside_a_replaced_marker_moves_to_the_marker_start() {
        assert_eq!(
            format("### Tïtle", 2, 2, MarkdownCommand::Heading),
            ("## Tïtle".to_string(), 0..0)
        );
        assert_eq!(
            format("  - [ ] tâsk", 5, 5, MarkdownCommand::BulletList),
            ("  - tâsk".to_string(), 2..2)
        );
        assert_eq!(
            format("a\n- [ ] b", 0, 5, MarkdownCommand::BulletList),
            ("- a\n- b".to_string(), 2..4)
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
