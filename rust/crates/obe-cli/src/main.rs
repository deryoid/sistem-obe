use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("health") | None => {
            let payload = obe_core::status();
            match serde_json::to_string(&payload) {
                Ok(json) => {
                    println!("{json}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("failed to serialize status: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(command) => {
            eprintln!("unknown command: {command}");
            ExitCode::FAILURE
        }
    }
}
