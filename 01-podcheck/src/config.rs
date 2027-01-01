#[derive(Debug, PartialEq)]
pub struct Config {
    pub path: String,
    pub namespace: Option<String>,
    pub max_restarts: u32,
    pub workers: usize,
}

const USAGE: &str = "usage: podcheck <file> [--namespace NS] [--max-restarts N] [--workers N]";

pub fn parse_args(args: &[String]) -> Result<Config, String> {
    let path = args.get(1).ok_or(USAGE)?;

    let mut namespace = None;
    let mut max_restarts = 3;
    let mut workers = 4;

    let mut rest = args.iter().skip(2);
    while let Some(flag) = rest.next() {
        let value = rest
            .next()
            .ok_or(format!("error: missing value for '{flag}'"))?;
        match flag.as_str() {
            "--namespace" => namespace = Some(value.clone()),
            "--max-restarts" => {
                max_restarts = value
                    .parse()
                    .map_err(|_| format!("error: invalid value for '{flag}': '{value}'"))?
            }
            "--workers" => {
                workers = value
                    .parse()
                    .map_err(|_| format!("error: invalid value for '{flag}': '{value}'"))?
            }
            _ => return Err(format!("error: unknown flag '{flag}'")),
        }
    }
    Ok(Config {
        path: path.clone(),
        namespace,
        max_restarts,
        workers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_path_gives_defaults() {
        let config = parse_args(&args(&["podcheck", "pods.txt"])).unwrap();
        assert_eq!(
            config,
            Config {
                path: "pods.txt".to_string(),
                namespace: None,
                max_restarts: 3,
                workers: 4
            }
        );
    }

    #[test]
    fn namespace_flag() {
        let config = parse_args(&args(&["podcheck", "pods.txt", "--namespace", "shop"])).unwrap();
        assert_eq!(config.namespace, Some("shop".to_string()));
    }

    #[test]
    fn all_flags_any_order() {
        let config = parse_args(&args(&[
            "podcheck",
            "pods.txt",
            "--workers",
            "8",
            "--namespace",
            "data",
            "--max-restarts",
            "5",
        ]))
        .unwrap();
        assert_eq!(
            config,
            Config {
                path: "pods.txt".to_string(),
                namespace: Some("data".to_string()),
                max_restarts: 5,
                workers: 8
            }
        )
    }

    #[test]
    fn no_path_is_error() {
        let config = parse_args(&args(&["podcheck"]));
        assert_eq!(config, Err(USAGE.to_string()))
    }

    #[test]
    fn missing_value_is_error() {
        let config = parse_args(&args(&["podcheck", "pods.txt", "--workers"]));
        assert_eq!(
            config,
            Err("error: missing value for '--workers'".to_string())
        )
    }

    #[test]
    fn non_number_is_error() {
        let config = parse_args(&args(&["podcheck", "pods.txt", "--workers", "abc"]));
        assert_eq!(
            config,
            Err("error: invalid value for '--workers': 'abc'".to_string())
        )
    }

    #[test]
    fn unknown_flag_is_error() {
        let config = parse_args(&args(&["podcheck", "pods.txt", "--unknown", "value"]));
        assert_eq!(config, Err("error: unknown flag '--unknown'".to_string()))
    }
}
