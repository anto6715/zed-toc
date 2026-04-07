use crate::anchor::{slugify, unique_slug};
use crate::rewrite::managed_block_range;
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;

pub const TOC_START_MARKER: &str = "<!-- toc:start -->";
pub const TOC_END_MARKER: &str = "<!-- toc:end -->";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: u32,
    pub text: String,
    pub anchor: String,
}

pub fn extract_headings(markdown: &str) -> Vec<Heading> {
    let scan_source = strip_managed_toc_block(markdown);
    let parser = Parser::new_ext(&scan_source, Options::all());
    let mut headings = Vec::new();
    let mut seen = HashMap::new();
    let mut current_level = None;
    let mut current_text = String::new();

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current_level = Some(level);
                current_text.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                let Some(level) = current_level.take() else {
                    continue;
                };

                let level = heading_level_number(level);
                if level == 1 {
                    current_text.clear();
                    continue;
                }

                let text = normalize_heading_text(&current_text);
                if text.is_empty() {
                    current_text.clear();
                    continue;
                }

                let base = slugify(&text);
                let anchor = unique_slug(&base, &mut seen);
                headings.push(Heading {
                    level,
                    text,
                    anchor,
                });
                current_text.clear();
            }
            Event::Text(text) | Event::Code(text) => {
                if current_level.is_some() {
                    current_text.push_str(&text);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if current_level.is_some() {
                    current_text.push(' ');
                }
            }
            _ => {}
        }
    }

    headings
}

pub fn render_toc_block(headings: &[Heading]) -> String {
    render_toc_block_with_newline(headings, "\n")
}

pub(crate) fn render_toc_block_with_newline(headings: &[Heading], newline: &str) -> String {
    let mut block = String::new();
    block.push_str(TOC_START_MARKER);
    block.push_str(newline);
    block.push_str("## Table of Contents");
    block.push_str(newline);

    if headings.is_empty() {
        block.push_str(newline);
    } else {
        block.push_str(newline);
        for heading in headings {
            let indent = "  ".repeat(heading.level.saturating_sub(2) as usize);
            let text = escape_link_text(&heading.text);
            block.push_str(&indent);
            block.push_str("- [");
            block.push_str(&text);
            block.push_str("](#");
            block.push_str(&heading.anchor);
            block.push(')');
            block.push_str(newline);
        }
    }

    block.push_str(TOC_END_MARKER);
    block
}

fn normalize_heading_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn escape_link_text(text: &str) -> String {
    let mut escaped = String::new();
    for ch in text.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '[' => escaped.push_str("\\["),
            ']' => escaped.push_str("\\]"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

fn heading_level_number(level: HeadingLevel) -> u32 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn strip_managed_toc_block(markdown: &str) -> String {
    let Ok(Some((start, end))) = managed_block_range(markdown) else {
        return markdown.to_string();
    };

    let mut stripped = String::with_capacity(markdown.len());
    stripped.push_str(&markdown[..start]);
    stripped.push_str(&markdown[end..]);
    stripped
}

#[cfg(test)]
mod tests {
    use super::{Heading, extract_headings, render_toc_block};

    #[test]
    fn extracts_setext_and_atx_headings_without_h1() {
        let markdown = "\
# Title

Overview
========

## Usage

### Install
";

        let headings = extract_headings(markdown);

        assert_eq!(
            headings,
            vec![
                Heading {
                    level: 2,
                    text: "Usage".to_string(),
                    anchor: "usage".to_string(),
                },
                Heading {
                    level: 3,
                    text: "Install".to_string(),
                    anchor: "install".to_string(),
                },
            ]
        );
    }

    #[test]
    fn ignores_fenced_code_blocks_and_existing_managed_toc() {
        let markdown = "\
# Title

<!-- toc:start -->
## Table of Contents

- [Old](#old)
<!-- toc:end -->

```md
## Not a heading
```

## Real Heading
";

        let headings = extract_headings(markdown);

        assert_eq!(
            headings,
            vec![Heading {
                level: 2,
                text: "Real Heading".to_string(),
                anchor: "real-heading".to_string(),
            }]
        );
    }

    #[test]
    fn suffixes_duplicate_anchors() {
        let markdown = "\
# Title

## Usage
## Usage
";

        let headings = extract_headings(markdown);

        assert_eq!(headings[0].anchor, "usage");
        assert_eq!(headings[1].anchor, "usage-1");
    }

    #[test]
    fn renders_nested_markdown_list() {
        let headings = vec![
            Heading {
                level: 2,
                text: "Usage".to_string(),
                anchor: "usage".to_string(),
            },
            Heading {
                level: 4,
                text: "Flags".to_string(),
                anchor: "flags".to_string(),
            },
        ];

        let rendered = render_toc_block(&headings);

        assert_eq!(
            rendered,
            "\
<!-- toc:start -->
## Table of Contents

- [Usage](#usage)
    - [Flags](#flags)
<!-- toc:end -->"
        );
    }
}
