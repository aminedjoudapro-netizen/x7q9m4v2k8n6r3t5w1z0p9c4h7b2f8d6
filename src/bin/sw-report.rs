use std::process::ExitCode;
fn main() -> ExitCode {
    if std::env::args_os().len() != 1 {
        eprintln!("Usage: sw-report.exe > report.json");
        return ExitCode::from(2);
    }
    match systemworks::collect()
        .and_then(|report| serde_json::to_string_pretty(&report).map_err(|e| e.to_string()))
    {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
