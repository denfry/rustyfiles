//! Run from the dock (#4875). Only an explicit submission here starts a program.
//! The shortcut socket can open the field, but never supplies its contents.

use std::path::{Path, PathBuf};

use crate::{runcmd, shell};
use rf_core::addrcmd::{self, CommandLine};

#[derive(Debug, PartialEq)]
enum Target {
    Open(PathBuf),
    Program(PathBuf, Vec<String>),
}

// Unlike a desktop file's Exec line, typing \t means an escaped letter, not a tab.
// No shell evaluation, redirection or expansion of the argument strings.
fn words(line: &str) -> Option<Vec<String>> {
    let mut args = Vec::new();
    let mut word = String::new();
    let mut begun = false;
    let mut quote = None;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            c if quote == Some(c) => quote = None,
            '"' | '\'' if quote.is_none() => quote = Some(c),
            '\\' if quote.is_none() || (quote == Some('"') && matches!(chars.peek(), Some('"' | '\\' | '$' | '`'))) => {
                word.push(chars.next()?);
            }
            c if c.is_whitespace() && quote.is_none() => {
                if begun {
                    args.push(std::mem::take(&mut word));
                    begun = false;
                }
                continue;
            }
            c => word.push(c),
        }
        begun = true;
    }
    if begun {
        args.push(word);
    }
    (quote.is_none() && !args.first()?.is_empty()).then_some(args)
}

fn path_in(text: &str, home: &Path) -> PathBuf {
    if text == "~" { return home.to_owned(); }
    home.join(text.strip_prefix("~/").unwrap_or(text))
}

fn resolve(line: &str, home: &Path, dirs: &[PathBuf]) -> Option<Target> {
    if line.contains(['\0', '\n', '\r']) { return None; }
    let line = line.trim();
    if line.is_empty() { return None; }
    // A pasted path can contain spaces and quote marks. Try the whole path before
    // splitting it, so a shorter executable with the same prefix cannot take over.
    if line.contains('/') && !addrcmd::looks_like_url(line) {
        let path = path_in(line, home);
        if path.exists() {
            return Some(if runcmd::is_program_file(&path) { Target::Program(path, Vec::new()) } else { Target::Open(path) });
        }
    }
    let mut words = words(line)?;
    let name = words.remove(0);
    if addrcmd::looks_like_url(&name) || name.starts_with("mailto:") {
        return words.is_empty().then(|| Target::Open(name.into()));
    }
    let path = path_in(&name, home);
    let program = if name.contains('/') { path.to_string_lossy().into_owned() } else { name };
    let reading = CommandLine { program, args: String::new() };
    if let Some(found) = runcmd::find_with(&[reading], home, dirs, &runcmd::is_program_file) {
        return Some(Target::Program(found.exe, words));
    }
    (words.is_empty() && path.exists() && !runcmd::is_program_file(&path)).then_some(Target::Open(path))
}

/// The file checks, PATH search and process creation all belong on a worker.
pub fn run(line: &str) -> bool {
    let Some(home) = dirs::home_dir() else { return false };
    match resolve(line, &home, &runcmd::search_dirs()) {
        Some(Target::Open(path)) => shell::open(&path).is_ok(),
        Some(Target::Program(exe, args)) => shell::spawn_detached(&exe, args, Some(&home)).is_ok(),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_keeps_quoted_arguments_and_does_not_invoke_a_shell() {
        let home = Path::new("/tmp");
        let p = PathBuf::from("/bin/echo");
        let dirs = [PathBuf::from("/bin")];
        assert_eq!(resolve(r#"echo "two words" '' café\ file '$HOME' ; whoami"#, home, &dirs),
            Some(Target::Program(p, ["two words", "", "café file", "$HOME", ";", "whoami"].map(String::from).to_vec())));
        for invalid in ["", "  ", "''", "echo 'unfinished", "echo \\", "echo\nid", "echo\0", "echo\rwhoami"] {
            assert_eq!(resolve(invalid, home, &dirs), None, "{invalid:?}");
        }
    }

    #[test]
    fn run_opens_paths_and_urls_and_only_searches_path_for_a_bare_program() {
        let home = Path::new("/bin");
        assert_eq!(resolve("echo", home, &[]), None);
        assert_eq!(resolve("~/echo", home, &[]), Some(Target::Program(home.join("echo"), Vec::new())));
        assert_eq!(resolve("~", home, &[]), Some(Target::Open(home.into())));
        assert_eq!(resolve("https://example.invalid/a?x=1&y=two", home, &[]),
            Some(Target::Open("https://example.invalid/a?x=1&y=two".into())));
        let dir = std::env::temp_dir().join(format!("rf run {} café", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("a file.txt");
        std::fs::write(&file, b"example").unwrap();
        assert_eq!(resolve(file.to_str().unwrap(), home, &[]), Some(Target::Open(file.clone())));
        assert_eq!(resolve(&format!("\"{}\"", dir.display()), home, &[]), Some(Target::Open(dir.clone())));
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
