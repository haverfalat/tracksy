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
        Ok(code) => code,
        Err(error) => {
            eprintln!(
                "{}  {}",
                console::style("   ERROR").for_stderr().red().bold(),
                error
            );
            std::process::ExitCode::FAILURE
        }
    }
}
