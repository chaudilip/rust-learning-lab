#[derive(Debug, PartialEq)]
pub struct Config {
    pub path: String,
    pub namespace: Option<String>,
    pub max_restarts: u32,
    pub workers: usize,
}

const USAGE: &str = "usage: podcheck: <file> [--namespace NS] [--max_restarts N] [--workers N]";

pub fn parse_args(args: &[String]) -> Result<Config, String> {
    let path = args.get(1).ok_or(Err(USAGE));
}
