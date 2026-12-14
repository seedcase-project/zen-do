use std::io::{self, Write};

/// Prompts on stderr and returns whether the user confirms publication.
///
/// # Errors
///
/// Returns an error if flushing stderr or reading the reply fails.
pub fn confirm_publish(prompt: &str) -> io::Result<bool> {
    eprint!("{prompt} [y/N] ");
    io::stderr().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    let answer = answer.trim();
    Ok(answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes"))
}
