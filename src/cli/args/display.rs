use clap::{Args, ValueEnum};

#[derive(Clone, Copy, ValueEnum)]
pub enum Color {
    Auto,
    Always,
    Never,
}

#[derive(Args)]
pub struct DisplayArgs {
    /// Machine-readable JSON output; progress is hidden
    #[arg(long)]
    pub json: bool,
    /// Hide normal status output and progress
    #[arg(short, long)]
    pub quiet: bool,
    /// Show complete backend error messages
    #[arg(short, long)]
    pub verbose: bool,
    /// Terminal color behavior
    #[arg(long, value_enum, default_value = "auto")]
    pub color: Color,
}
