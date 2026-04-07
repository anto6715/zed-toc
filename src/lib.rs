pub mod anchor;
pub mod rewrite;
pub mod toc;

pub use rewrite::{TocUpdate, UpdateError, is_markdown_path, update_markdown_toc};
pub use toc::{Heading, TOC_END_MARKER, TOC_START_MARKER, extract_headings, render_toc_block};
