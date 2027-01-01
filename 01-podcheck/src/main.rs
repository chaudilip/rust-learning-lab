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

fn in_namespace(pod: &pod::Pod, namespace: &Option<String>) -> bool {
    match namespace {
        None => true,
        Some(ns) => pod.namespace == *ns,
    }
}

fn run() -> Result<bool, String> {
    let args: Vec<String> = env::args().collect();
    let config = config::parse_args(&args)?;
    let content = fs::read_to_string(&config.path)
        .map_err(|e| format!("error: cannot read '{}': {}", config.path, e))?;
    let pods = pod::parse_pods(&content)?;
    let pods: Vec<pod::Pod> = pods
        .into_iter()
        .filter(|pod| in_namespace(pod, &config.namespace))
        .collect();
    let checks: Vec<Box<dyn check::Check>> = vec![
        Box::new(check::IsRunning),
        Box::new(check::MaxRestarts(config.max_restarts)),
    ];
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

    #[test]
    fn no_namespace() {
        assert!(in_namespace(&web2(), &None))
    }

    #[test]
    fn namespace_in_file() {
        assert!(in_namespace(&web2(), &Some("shop".to_string())))
    }

    #[test]
    fn namespace_not_in_file() {
        assert!(!in_namespace(&web2(), &Some("data".to_string())))
    }
}
