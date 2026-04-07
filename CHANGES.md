# Changelog

<!-- towncrier release notes start -->

## __[0.2.0](https://github.com/anto6715/zed-toc/tree/0.2.0) - 2026-04-07__

### 🚀 Enhancements

 - Add a `--check` mode so `zed-toc` can verify whether a Markdown file's managed TOC is current without rewriting the file.

### 🔧 Fixes

 - Avoid rewriting TOC marker examples inside fenced code blocks, preserve CRLF line endings, and place inserted TOCs after the first real Markdown H1 instead of heading-like code.
