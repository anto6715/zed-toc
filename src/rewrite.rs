use crate::toc::{TOC_END_MARKER, TOC_START_MARKER, extract_headings, render_toc_block};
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
    let toc_block = render_toc_block(&extract_headings(markdown));
    let content = if let Some((start, end)) = managed_range {
        replace_managed_block(markdown, start, end, &toc_block)
    } else {
        insert_managed_block(markdown, &toc_block)
    };

    let changed = content != markdown;
    Ok(TocUpdate { content, changed })
}

fn managed_block_range(markdown: &str) -> Result<Option<(usize, usize)>, UpdateError> {
    let starts = markdown.match_indices(TOC_START_MARKER).collect::<Vec<_>>();
    let ends = markdown.match_indices(TOC_END_MARKER).collect::<Vec<_>>();

    match (starts.len(), ends.len()) {
        (0, 0) => Ok(None),
        (1, 1) => {
            let start = starts[0].0;
            let end = ends[0].0;
            if start >= end {
                return Err(UpdateError::UnbalancedTocMarkers);
            }
            Ok(Some((start, end + TOC_END_MARKER.len())))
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

fn insert_managed_block(markdown: &str, toc_block: &str) -> String {
    let insert_at = insertion_point(markdown);
    let before = &markdown[..insert_at];
    let after = &markdown[insert_at..];

    let mut updated = String::with_capacity(markdown.len() + toc_block.len() + 4);
    updated.push_str(before);

    if !before.is_empty() {
        if before.ends_with("\n\n") || before.ends_with("\r\n\r\n") {
            // Already separated by a blank line.
        } else if before.ends_with('\n') {
            updated.push('\n');
        } else {
            updated.push_str("\n\n");
        }
    }

    updated.push_str(toc_block);

    if after.is_empty() {
        updated.push('\n');
        return updated;
    }

    updated.push('\n');
    if !after.starts_with('\n') && !after.starts_with("\r\n") {
        updated.push('\n');
    }
    updated.push_str(after);
    updated
}

fn insertion_point(markdown: &str) -> usize {
    let after_front_matter = yaml_front_matter_end(markdown).unwrap_or(0);
    first_h1_end(markdown, after_front_matter).unwrap_or(after_front_matter)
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
    let mut offset = start;
    let mut in_managed_block = false;
    let mut fence = None;
    let mut previous_nonblank = false;

    for line in markdown[start..].split_inclusive('\n') {
        let body = line_body(line);
        let trimmed = body.trim();

        if in_managed_block {
            if trimmed == TOC_END_MARKER {
                in_managed_block = false;
            }
            previous_nonblank = false;
            offset += line.len();
            continue;
        }

        if trimmed == TOC_START_MARKER {
            in_managed_block = true;
            previous_nonblank = false;
            offset += line.len();
            continue;
        }

        if let Some(fence_char) = fence {
            if is_fence_delimiter(trimmed, fence_char) {
                fence = None;
            }
            previous_nonblank = false;
            offset += line.len();
            continue;
        }

        if let Some(fence_char) = opening_fence(trimmed) {
            fence = Some(fence_char);
            previous_nonblank = false;
            offset += line.len();
            continue;
        }

        if atx_heading_level(body) == Some(1) {
            return Some(skip_blank_lines(markdown, offset + line.len()));
        }

        if previous_nonblank && is_setext_h1_underline(trimmed) {
            return Some(skip_blank_lines(markdown, offset + line.len()));
        }

        previous_nonblank = !trimmed.is_empty();
        offset += line.len();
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

fn opening_fence(trimmed: &str) -> Option<char> {
    if trimmed.starts_with("```") {
        Some('`')
    } else if trimmed.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

fn is_fence_delimiter(trimmed: &str, fence_char: char) -> bool {
    let mut chars = trimmed.chars();
    let prefix_len = chars.by_ref().take_while(|ch| *ch == fence_char).count();
    prefix_len >= 3
}

fn atx_heading_level(line: &str) -> Option<usize> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|ch| *ch == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }

    let remainder = &trimmed[level..];
    if remainder.is_empty() || remainder.starts_with(char::is_whitespace) {
        Some(level)
    } else {
        None
    }
}

fn is_setext_h1_underline(line: &str) -> bool {
    !line.is_empty() && line.chars().all(|ch| ch == '=')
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
}
