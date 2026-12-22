mod cli;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let result = tokio::select! {
        result = cli::run() => result,
        _ = tokio::signal::ctrl_c() => {
            eprintln!("Cancelled");
            return std::process::ExitCode::from(130);
        }
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{} {}", console::style("ERROR").red().bold(), error);
            std::process::ExitCode::FAILURE
        }
    }
}
