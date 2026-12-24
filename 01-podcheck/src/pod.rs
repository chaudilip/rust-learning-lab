#[derive(Debug, PartialEq)]
pub enum Phase {
    Pending,
    Running,
    Succeeded,
    Failed,
}

#[derive(Debug, PartialEq)]
pub struct Pod {
    pub name: String,
    pub namespace: String,
    pub restarts: u32,
    pub phase: Phase,
}

fn parse_phase(phase_str: &str) -> Result<Phase, String> {
    match phase_str {
        "Pending" => Ok(Phase::Pending),
        "Running" => Ok(Phase::Running),
        "Succeeded" => Ok(Phase::Succeeded),
        "Failed" => Ok(Phase::Failed),
        _ => Err(format!("unknown phase '{}'", phase_str)),
    }
}

fn parse_line(line: &str) -> Result<Pod, String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(format!(
            "expected 4 fields (name namespace restarts phase), found {}",
            parts.len()
        ));
    }
    let restarts = parts[2]
        .parse::<u32>()
        .map_err(|_| format!("restarts is not a number: '{}'", parts[2]))?;
    let phase = parse_phase(parts[3])?;
    Ok(Pod {
        name: parts[0].to_string(),
        namespace: parts[1].to_string(),
        restarts,
        phase,
    })
}

pub fn parse_pods(content: &str) -> Result<Vec<Pod>, String> {
    let mut pods = Vec::new();
    for (i, line) in content.lines().enumerate() {
        let line_number = i + 1;
        let trimmed = line.trim();
        if trimmed.starts_with("#") || trimmed.is_empty() {
            continue;
        };
        let pod = parse_line(trimmed)
            .map_err(|detail| format!("error: line {}: {}", line_number, detail))?;
        pods.push(pod);
    }
    Ok(pods)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_a_valid_line() {
        let pod = parse_line("web-1 shop 3 Running").unwrap();
        assert_eq!(
            pod,
            Pod {
                name: String::from("web-1"),
                namespace: String::from("shop"),
                restarts: 3,
                phase: Phase::Running
            }
        );
    }

    #[test]
    fn rejects_an_unknown_phase() {
        assert_eq!(
            parse_line("web-1 shop 3 Runing"),
            Err(String::from("unknown phase 'Runing'"))
        );
    }

    #[test]
    fn rejects_too_few_fields() {
        assert_eq!(
            parse_line("web-1 shop 3"),
            Err(String::from(
                "expected 4 fields (name namespace restarts phase), found 3"
            ))
        );
    }

    #[test]
    fn rejects_too_many_fields() {
        assert_eq!(
            parse_line("web-1 shop 3 Running unknown"),
            Err(String::from(
                "expected 4 fields (name namespace restarts phase), found 5"
            ))
        );
    }

    #[test]
    fn rejects_non_numeric_restarts() {
        assert_eq!(
            parse_line("web-1 show x Running"),
            Err(String::from("restarts is not a number: 'x'"))
        );
    }

    #[test]
    fn rejects_negative_restarts() {
        assert_eq!(
            parse_line("web-1 show -1 Running"),
            Err(String::from("restarts is not a number: '-1'"))
        );
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let content = "
        # comment


        web-1 shop 3 Running
        # another comment
        api-1 backend 0 Pending
    ";
        let pods = parse_pods(content).unwrap();
        assert_eq!(pods.len(), 2);
    }

    #[test]
    fn handles_windows_line_endings() {
        assert_eq!(
            parse_pods("web-1 shop 0 Running\r\ndns kube-system 1 Running\r\n")
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn error_names_the_right_line() {
        let content = "\
        # comment
        web-1 shop 3 Running
        bad-pod shop x Running";

        let result = parse_pods(content);

        assert!(
            result.unwrap_err().starts_with("error: line 3: "),
            "Expected error on line 3"
        );
    }

    #[test]
    fn parses_all_four_phases() {
        let cases = [
            ("Pending", Phase::Pending),
            ("Running", Phase::Running),
            ("Succeeded", Phase::Succeeded),
            ("Failed", Phase::Failed),
        ];

        for (input, expected) in cases {
            assert_eq!(parse_phase(input), Ok(expected))
        }
    }
}
