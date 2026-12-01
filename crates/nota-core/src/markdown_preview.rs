use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

/// The Markdown that Preview renders.
///
/// The shell shows the Note Title above the body. A leading top-level heading
/// that repeats the title is left out so the title does not appear twice.
pub fn preview_markdown<'a>(title: &str, content: &'a str) -> &'a str {
    let mut events = Parser::new(content).into_offset_iter();
    let Some((
        Event::Start(Tag::Heading {
            level: HeadingLevel::H1,
            ..
        }),
        heading,
    )) = events.next()
    else {
        return content;
    };
    let mut heading_text = String::new();
    for (event, _) in events {
        match event {
            Event::End(TagEnd::Heading(HeadingLevel::H1)) => break,
            Event::Text(text) | Event::Code(text) => heading_text.push_str(&text),
            _ => {}
        }
    }
    if heading_text.trim() == title.trim() {
        &content[heading.end..]
    } else {
        content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leading_heading_that_repeats_the_title_is_left_out() {
        assert_eq!(
            preview_markdown("Markdown preview tour", "# Markdown preview tour\n\nBody"),
            "\nBody"
        );
        assert_eq!(
            preview_markdown("Tour", "\n\n#   Tour  \nBody"),
            "Body",
            "blank lines and padding do not hide the match"
        );
        assert_eq!(
            preview_markdown("Use code", "# Use `code`\n\nBody"),
            "\nBody"
        );
        assert_eq!(preview_markdown("Tour", "Tour\n====\n\nBody"), "\nBody");
        assert_eq!(preview_markdown("Tour", "# Tour"), "");
    }

    #[test]
    fn other_headings_stay() {
        let different = "# Release notes\n\nBody";
        assert_eq!(preview_markdown("Roadmap", different), different);
        let later = "Intro\n\n# Roadmap\n\nBody";
        assert_eq!(preview_markdown("Roadmap", later), later);
        let second_level = "## Roadmap\n\nBody";
        assert_eq!(preview_markdown("Roadmap", second_level), second_level);
        let repeated = "# Roadmap\n\n# Roadmap\n";
        assert_eq!(preview_markdown("Roadmap", repeated), "\n# Roadmap\n");
    }
}
