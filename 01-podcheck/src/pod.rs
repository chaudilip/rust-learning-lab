#[derive(Debug, PartialEq)]
pub enum Phase {
    Pending,
    Running,
    Succeeded,
    Failed,
}

#[derive(Debug, PartialEq)]
pub struct Pod {
    name: String,
    namespace: String,
    restarts: u32,
    phase: Phase,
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
}
