use crate::domain::UpdateOutcome;
use colored::Colorize;

/// Prints a human-readable summary of a `kuroko update` run.
pub fn print_update_report(outcome: &UpdateOutcome) {
    println!("\n  {}", "─── Self-Update Report ───".bright_cyan().bold());

    match outcome {
        UpdateOutcome::UpToDate { current, latest } => {
            println!(
                "  Current: {}   Latest: {}",
                current.bright_white(),
                latest.bright_white()
            );
            println!(
                "\n  {} {}\n",
                "✔".green().bold(),
                "Already running the latest release.".green()
            );
        }
        UpdateOutcome::Available { current, latest } => {
            println!(
                "  Current: {}   Latest: {}",
                current.bright_white(),
                latest.yellow().bold()
            );
            println!(
                "\n  {} {}\n",
                "↑".yellow().bold(),
                "A newer release is available. Run `kuroko update` to install it.".yellow()
            );
        }
        UpdateOutcome::Updated { from, to, path } => {
            println!("  {} → {}", from.bright_white(), to.green().bold());
            println!("  Path: {}", path.display().to_string().cyan());
            println!(
                "\n  {} {}\n",
                "✔".green().bold(),
                "Kuroko updated successfully.".green().bold()
            );
        }
        UpdateOutcome::BuiltFromSource { to } => {
            println!("  Installed: {}", to.green().bold());
            println!(
                "\n  {} {}\n",
                "✔".green().bold(),
                "Compiled and installed from source via cargo.".green()
            );
        }
    }
}
