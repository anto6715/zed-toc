use crate::toc::{
    TOC_END_MARKER, TOC_START_MARKER, extract_headings, render_toc_block_with_newline,
};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, TagEnd};
use std::fmt::{self, Display};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocUpdate {
    pub content: String,
    pub changed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    DuplicateTocMarkers,
    UnbalancedTocMarkers,
}

impl Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateTocMarkers => {
                write!(f, "expected at most one managed TOC block in the file")
            }
            Self::UnbalancedTocMarkers => {
                write!(
                    f,
                    "found an incomplete managed TOC block; both markers are required"
                )
            }
        }
    }
}

impl std::error::Error for UpdateError {}

pub fn is_markdown_path(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };

    matches!(
        extension.to_ascii_lowercase().as_str(),
        "md" | "markdown" | "mdown" | "mkd" | "mkdn"
    )
}

pub fn update_markdown_toc(markdown: &str) -> Result<TocUpdate, UpdateError> {
    let managed_range = managed_block_range(markdown)?;
    let newline = detect_newline(markdown);
    let toc_block = render_toc_block_with_newline(&extract_headings(markdown), newline);
    let content = if let Some((start, end)) = managed_range {
        replace_managed_block(markdown, start, end, &toc_block)
    } else {
        insert_managed_block(markdown, &toc_block, newline)
    };

    let changed = content != markdown;
    Ok(TocUpdate { content, changed })
}

pub(crate) fn managed_block_range(markdown: &str) -> Result<Option<(usize, usize)>, UpdateError> {
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    let mut fence = None;
    let mut offset = 0;

    for line in markdown.split_inclusive('\n') {
        let body = line_body(line);

        if let Some(fence_char) = fence {
            if is_fence_delimiter(body, fence_char) {
                fence = None;
            }
            offset += line.len();
            continue;
        }

        if let Some(fence_char) = opening_fence(body) {
            fence = Some(fence_char);
            offset += line.len();
            continue;
        }

        let Some(candidate) = strip_optional_indent(body) else {
            offset += line.len();
            continue;
        };

        let trimmed = candidate.trim();
        if trimmed == TOC_START_MARKER {
            starts.push(offset);
        } else if trimmed == TOC_END_MARKER {
            ends.push(offset + body.len());
        }

        offset += line.len();
    }

    match (starts.len(), ends.len()) {
        (0, 0) => Ok(None),
        (1, 1) => {
            let start = starts[0];
            let end = ends[0];
            if start >= end {
                return Err(UpdateError::UnbalancedTocMarkers);
            }
            Ok(Some((start, end)))
        }
        (0, _) | (_, 0) => Err(UpdateError::UnbalancedTocMarkers),
        _ => Err(UpdateError::DuplicateTocMarkers),
    }
}

fn replace_managed_block(markdown: &str, start: usize, end: usize, toc_block: &str) -> String {
    let mut updated = String::with_capacity(markdown.len() + toc_block.len());
    updated.push_str(&markdown[..start]);
    updated.push_str(toc_block);
    updated.push_str(&markdown[end..]);
    updated
}

fn insert_managed_block(markdown: &str, toc_block: &str, newline: &str) -> String {
    let insert_at = insertion_point(markdown);
    let before = &markdown[..insert_at];
    let after = &markdown[insert_at..];

    let mut updated = String::with_capacity(markdown.len() + toc_block.len() + 4);
    updated.push_str(before);

    if !before.is_empty() {
        if ends_with_blank_line(before, newline) {
            // Already separated by a blank line.
        } else if before.ends_with('\n') {
            updated.push_str(newline);
        } else {
            updated.push_str(newline);
            updated.push_str(newline);
        }
    }

    updated.push_str(toc_block);

    if after.is_empty() {
        updated.push_str(newline);
        return updated;
    }

    updated.push_str(newline);
    if !starts_with_newline(after) {
        updated.push_str(newline);
    }
    updated.push_str(after);
    updated
}

fn insertion_point(markdown: &str) -> usize {
    let after_front_matter = yaml_front_matter_end(markdown).unwrap_or(0);
    first_h1_end(markdown, after_front_matter).unwrap_or(after_front_matter)
}

fn detect_newline(markdown: &str) -> &'static str {
    if markdown.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn yaml_front_matter_end(markdown: &str) -> Option<usize> {
    let mut offset = 0;
    let mut lines = markdown.split_inclusive('\n');
    let first = lines.next()?;

    if line_body(first) != "---" {
        return None;
    }

    offset += first.len();
    for line in lines {
        offset += line.len();
        let trimmed = line_body(line).trim();
        if trimmed == "---" || trimmed == "..." {
            return Some(skip_blank_lines(markdown, offset));
        }
    }

    None
}

fn first_h1_end(markdown: &str, start: usize) -> Option<usize> {
    for (event, range) in Parser::new_ext(&markdown[start..], Options::all()).into_offset_iter() {
        if matches!(event, Event::End(TagEnd::Heading(HeadingLevel::H1))) {
            return Some(skip_blank_lines(markdown, start + range.end));
        }
    }

    None
}

fn skip_blank_lines(markdown: &str, start: usize) -> usize {
    let mut offset = start;
    for line in markdown[start..].split_inclusive('\n') {
        if line_body(line).trim().is_empty() {
            offset += line.len();
        } else {
            break;
        }
    }
    offset
}

fn line_body(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

fn strip_optional_indent(line: &str) -> Option<&str> {
    let mut index = 0;
    let bytes = line.as_bytes();

    while index < bytes.len() && bytes[index] == b' ' {
        index += 1;
        if index > 3 {
            return None;
        }
    }

    if bytes.get(index) == Some(&b'\t') {
        return None;
    }

    Some(&line[index..])
}

fn opening_fence(line: &str) -> Option<char> {
    let candidate = strip_optional_indent(line)?;
    if candidate.starts_with("```") {
        Some('`')
    } else if candidate.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

fn is_fence_delimiter(line: &str, fence_char: char) -> bool {
    let Some(candidate) = strip_optional_indent(line) else {
        return false;
    };
    let mut chars = candidate.chars();
    let prefix_len = chars.by_ref().take_while(|ch| *ch == fence_char).count();
    prefix_len >= 3
}

fn ends_with_blank_line(text: &str, newline: &str) -> bool {
    let Some(without_last_newline) = text.strip_suffix(newline) else {
        return false;
    };
    without_last_newline.ends_with(newline)
}

fn starts_with_newline(text: &str) -> bool {
    text.starts_with("\r\n") || text.starts_with('\n')
}

#[cfg(test)]
mod tests {
    use super::{UpdateError, update_markdown_toc};

    #[test]
    fn inserts_block_after_first_h1() {
        let input = "\
# Title

## Usage
";

        let update = update_markdown_toc(input).unwrap();

        assert_eq!(
            update.content,
            "\
# Title

<!-- toc:start -->
## Table of Contents

- [Usage](#usage)
<!-- toc:end -->

## Usage
"
        );
        assert!(update.changed);
    }

    #[test]
    fn inserts_after_yaml_front_matter_when_no_h1_exists() {
        let input = "\
---
title: Demo
---

## Usage
";

        let update = update_markdown_toc(input).unwrap();

        assert_eq!(
            update.content,
            "\
---
title: Demo
---

<!-- toc:start -->
## Table of Contents

- [Usage](#usage)
<!-- toc:end -->

## Usage
"
        );
    }

    #[test]
    fn replaces_existing_managed_block() {
        let input = "\
# Title

<!-- toc:start -->
## Table of Contents

- [Old](#old)
<!-- toc:end -->

## Usage
";

        let update = update_markdown_toc(input).unwrap();

        assert_eq!(update.content.matches("<!-- toc:start -->").count(), 1);
        assert!(update.content.contains("[Usage](#usage)"));
    }

    #[test]
    fn is_idempotent_after_first_run() {
        let input = "\
# Title

## Usage
";

        let first = update_markdown_toc(input).unwrap();
        let second = update_markdown_toc(&first.content).unwrap();

        assert!(first.changed);
        assert!(!second.changed);
    }

    #[test]
    fn rejects_unbalanced_markers() {
        let input = "\
# Title

<!-- toc:start -->
## Broken
";

        let error = update_markdown_toc(input).unwrap_err();

        assert_eq!(error, UpdateError::UnbalancedTocMarkers);
    }

    #[test]
    fn inserts_block_without_touching_fenced_marker_examples() {
        let input = "\
# Title

```md
<!-- toc:start -->
## Table of Contents

- [Old](#old)
<!-- toc:end -->
```

## Usage
";

        let update = update_markdown_toc(input).unwrap();

        assert_eq!(
            update.content,
            "\
# Title

<!-- toc:start -->
## Table of Contents

- [Usage](#usage)
<!-- toc:end -->

```md
<!-- toc:start -->
## Table of Contents

- [Old](#old)
<!-- toc:end -->
```

## Usage
"
        );
    }

    #[test]
    fn preserves_crlf_line_endings() {
        let input = "# Title\r\n\r\n## Usage\r\n";

        let update = update_markdown_toc(input).unwrap();

        assert_eq!(
            update.content,
            "# Title\r\n\r\n<!-- toc:start -->\r\n## Table of Contents\r\n\r\n- [Usage](#usage)\r\n<!-- toc:end -->\r\n\r\n## Usage\r\n"
        );
    }

    #[test]
    fn ignores_indented_code_when_placing_toc() {
        let input = "    # Title\n\n## Usage\n";

        let update = update_markdown_toc(input).unwrap();

        assert_eq!(
            update.content,
            "<!-- toc:start -->\n## Table of Contents\n\n- [Usage](#usage)\n<!-- toc:end -->\n\n    # Title\n\n## Usage\n"
        );
    }
}
