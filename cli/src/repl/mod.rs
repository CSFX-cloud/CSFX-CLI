mod commands;
mod dispatch;

use crate::display;
use colored::Colorize;
use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{CompletionType, Config, Context, Editor, Helper};
use std::borrow::Cow;

use commands::COMMANDS;
use dispatch::dispatch;

struct CsfxHelper;

impl Completer for CsfxHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let prefix = &line[..pos];
        let candidates: Vec<Pair> = COMMANDS
            .iter()
            .filter(|(cmd, _)| cmd.starts_with(prefix))
            .map(|(cmd, desc)| Pair {
                display: format!("{:<56} {}", cmd, desc.dimmed()),
                replacement: cmd.to_string(),
            })
            .collect();
        Ok((0, candidates))
    }
}

impl Hinter for CsfxHelper {
    type Hint = String;

    fn hint(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> Option<String> {
        if pos < line.len() {
            return None;
        }
        COMMANDS
            .iter()
            .find(|(cmd, _)| cmd.starts_with(line) && *cmd != line)
            .map(|(cmd, _)| cmd[line.len()..].to_string())
    }
}

impl Highlighter for CsfxHelper {
    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Cow::Owned(hint.dimmed().to_string())
    }
}

impl Validator for CsfxHelper {}

impl Helper for CsfxHelper {}

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::builder()
        .completion_type(CompletionType::List)
        .build();

    let mut rl: Editor<CsfxHelper, _> = Editor::with_config(config)?;
    rl.set_helper(Some(CsfxHelper));

    let history_path = crate::config::ensure_private_dir()
        .ok()
        .map(|_| crate::config::get_history_path());

    if let Some(ref path) = history_path {
        let _ = rl.load_history(path);
    }

    println!(
        "  {}",
        "Tab for completion, arrow keys for history, exit to quit".dimmed()
    );
    println!();

    loop {
        let prompt = format!("{} ", "csfx>".truecolor(220, 220, 220));

        match rl.readline(&prompt) {
            Ok(line) => {
                let trimmed = line.trim().to_string();
                if trimmed.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(trimmed.as_str());

                if matches!(trimmed.as_str(), "exit" | "quit" | "q") {
                    break;
                }

                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if let Err(e) = dispatch(&parts).await {
                    display::error(&e.to_string());
                }
            }
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => {
                println!();
                break;
            }
            Err(e) => {
                display::error(&format!("readline error: {}", e));
                break;
            }
        }
    }

    if let Some(ref path) = history_path {
        let _ = rl.save_history(path);
        let _ = crate::config::ensure_private_dir();
    }

    Ok(())
}
