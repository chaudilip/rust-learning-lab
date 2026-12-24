use std::env;
use std::fs;
use std::process;
mod check;
mod pod;

fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let path = args
        .get(1)
        .ok_or("usage: podcheck <file> [--namespace NS] [--max-restarts N] [--workers N]")?;
    let content =
        fs::read_to_string(path).map_err(|e| format!("error: cannot read '{}': {}", path, e))?;
    let pods = pod::parse_pods(&content)?;
    let checks: Vec<Box<dyn check::Check>> =
        vec![Box::new(check::IsRunning), Box::new(check::MaxRestarts(3))];
    for pod in pods {
        println!("{} {:?}", pod.name, check::failed_checks(&checks, &pod));
    }
    Ok(())
}
