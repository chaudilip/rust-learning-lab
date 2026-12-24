use crate::pod::{Phase, Pod};

pub trait Check {
    fn name(&self) -> String;
    fn passes(&self, pod: &Pod) -> bool;
}

pub struct IsRunning;
pub struct MaxRestarts(pub u32);

impl Check for IsRunning {
    fn name(&self) -> String {
        String::from("running")
    }
    fn passes(&self, pod: &Pod) -> bool {
        matches!(pod.phase, Phase::Running | Phase::Succeeded)
    }
}

impl Check for MaxRestarts {
    fn name(&self) -> String {
        format!("restarts<={}", self.0)
    }

    fn passes(&self, pod: &Pod) -> bool {
        if pod.restarts > self.0 {
            return false;
        }
        true
    }
}

pub fn failed_checks(checks: &[Box<dyn Check>], pod: &Pod) -> Vec<String> {
    checks
        .iter()
        .filter(|check| !check.passes(pod))
        .map(|p| p.name())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pod(restarts: u32, phase: Phase) -> Pod {
        Pod {
            name: String::from("web-1"),
            namespace: String::from("shop"),
            restarts,
            phase,
        }
    }

    #[test]
    fn max_restarts_boundary() {
        assert!(MaxRestarts(3).passes(&pod(3, Phase::Running)));
        assert!(!MaxRestarts(3).passes(&pod(4, Phase::Running)));
    }

    #[test]
    fn is_running_passes_running_and_succeeded() {
        assert!(IsRunning.passes(&pod(0, Phase::Running)));
        assert!(IsRunning.passes(&pod(0, Phase::Succeeded)));
    }

    #[test]
    fn is_running_failes_pending_and_failed() {
        assert!(!IsRunning.passes(&pod(0, Phase::Pending)));
        assert!(!IsRunning.passes(&pod(0, Phase::Failed)));
    }

    #[test]
    fn max_restarts_zero_limit() {
        assert!(MaxRestarts(0).passes(&pod(0, Phase::Running)));
        assert!(!MaxRestarts(0).passes(&pod(1, Phase::Running)));
    }

    #[test]
    fn max_restarts_name() {
        assert_eq!(MaxRestarts(3).name(), "restarts<=3");
        assert_eq!(MaxRestarts(10).name(), "restarts<=10");
    }

    #[test]
    fn healthy_pod_fails_nothing() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(IsRunning), Box::new(MaxRestarts(3))];
        assert_eq!(
            failed_checks(&checks, &pod(2, Phase::Running)),
            Vec::<String>::new()
        )
    }

    #[test]
    fn fails_only_restarts() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(IsRunning), Box::new(MaxRestarts(3))];
        assert_eq!(
            failed_checks(&checks, &pod(7, Phase::Running)),
            vec!["restarts<=3"]
        )
    }

    #[test]
    fn fails_only_running() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(IsRunning), Box::new(MaxRestarts(3))];
        assert_eq!(
            failed_checks(&checks, &pod(2, Phase::Pending)),
            vec!["running"]
        )
    }

    #[test]
    fn fails_both_in_order() {
        let checks: Vec<Box<dyn Check>> = vec![Box::new(IsRunning), Box::new(MaxRestarts(3))];
        assert_eq!(
            failed_checks(&checks, &pod(9, Phase::Failed)),
            vec!["running", "restarts<=3"]
        )
    }

    #[test]
    fn no_checks_means_no_failure() {
        let checks: Vec<Box<dyn Check>> = Vec::new();
        let very_sick_pod = pod(9, Phase::Failed);
        assert_eq!(failed_checks(&checks, &very_sick_pod), Vec::<String>::new())
    }
}
