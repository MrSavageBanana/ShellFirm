use std::{thread, time::Duration};

use console::style;

/// show yes challenge text
const DENIED_TEXT: &str = "The command is not allowed.";
/// show to the user how can he cancel the command
const CANCEL_PROMPT_TEXT: &str = "^C to cancel";

/// Deny function will loop FOREVER until the user kill the process ^C.
/// it mean that the use command will never executed
pub fn deny() {
    eprintln!("{} type {}", DENIED_TEXT, get_cancel_string());
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

/// return cancel string with colorize format
fn get_cancel_string() -> String {
    format!("{}", style(CANCEL_PROMPT_TEXT).underlined().bold().italic())
}
