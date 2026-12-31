use std::env;
use std::fs;
use std::process;
mod check;
mod config;
mod pod;

fn main() {
    match run() {
        Err(message) => {
            eprintln!("{}", message);
            process::exit(2)
        }
        Ok(false) => process::exit(1),
        Ok(true) => {}
    }
}

fn run() -> Result<bool, String> {
    let args: Vec<String> = env::args().collect();
    let path = args
        .get(1)
        .ok_or("usage: podcheck <file> [--namespace NS] [--max-restarts N] [--workers N]")?;
    let content =
        fs::read_to_string(path).map_err(|e| format!("error: cannot read '{}': {}", path, e))?;
    let pods = pod::parse_pods(&content)?;
    let checks: Vec<Box<dyn check::Check>> =
        vec![Box::new(check::IsRunning), Box::new(check::MaxRestarts(3))];
    let mut failed_pods_count: usize = 0;
    for pod in &pods {
        let failed = check::failed_checks(&checks, pod);
        if let Some(line) = report_line(pod, &failed) {
            println!("{line}");
            failed_pods_count += 1
        }
    }
    println!(
        "\n{} pods checked, {} unhealthy",
        pods.len(),
        failed_pods_count
    );
    Ok(failed_pods_count == 0)
}

fn report_line(pod: &pod::Pod, failed: &[String]) -> Option<String> {
    if failed.is_empty() {
        return None;
    }
    Some(format!(
        "{} ({}): FAILED {}",
        pod.name,
        pod.namespace,
        failed.join(", "),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pod::{Phase, Pod};

    fn web2() -> Pod {
        Pod {
            name: String::from("web-2"),
            namespace: String::from("shop"),
            restarts: 7,
            phase: Phase::Running,
        }
    }

    #[test]
    fn healthy_pod_has_no_line() {
        let failed: Vec<String> = vec![];
        assert!(report_line(&web2(), &failed).is_none())
    }

    #[test]
    fn one_failure_line() {
        let failed = vec![String::from("restarts<=3")];
        let ans = report_line(&web2(), &failed);
        assert_eq!(ans, Some(String::from("web-2 (shop): FAILED restarts<=3")))
    }

    #[test]
    fn two_failure_joined_in_order() {
        let failed = vec![String::from("running"), String::from("restarts<=3")];
        let ans = report_line(&web2(), &failed);
        assert_eq!(
            ans,
            Some(String::from("web-2 (shop): FAILED running, restarts<=3"))
        )
    }
}
