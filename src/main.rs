use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use zed_toc::{is_markdown_path, update_markdown_toc};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        return Err(usage());
    };

    if args.next().is_some() {
        return Err(usage());
    }

    let path = PathBuf::from(path);
    if !is_markdown_path(&path) {
        return Err(format!(
            "expected a Markdown file path, got {}",
            path.display()
        ));
    }

    let original = fs::read_to_string(&path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    let update = update_markdown_toc(&original)
        .map_err(|error| format!("failed to update {}: {error}", path.display()))?;

    if update.changed {
        fs::write(&path, update.content)
            .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
        println!("updated TOC in {}", path.display());
    } else {
        println!("TOC already up to date in {}", path.display());
    }

    Ok(())
}

fn usage() -> String {
    "usage: zed-toc <path-to-markdown-file>".to_string()
}
