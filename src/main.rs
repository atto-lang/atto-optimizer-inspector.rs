use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

fn run(input: &str, args: &[String]) -> Result<String, String> {
    let [function] = args else {
        return Err("usage: atto-optimizer-inspector FUNCTION".into());
    };
    let (mut applied, mut missed) = (0, 0);
    let mut out = String::new();
    for (line, f) in rows(input) {
        let [name, pass, status, reason @ ..] = f.as_slice() else {
            return Err(format!("line {line}: invalid remark"));
        };
        if reason.is_empty() || !matches!(*status, "applied" | "missed") {
            return Err(format!("line {line}: invalid remark"));
        }
        if *name == function {
            if *status == "applied" {
                applied += 1
            } else {
                missed += 1
            }
            out.push_str(&format!("{pass} {status}: {}\n", reason.join(" ")));
        }
    }
    out.push_str(&format!("applied={applied} missed={missed}\n"));
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(run(include_str!("../examples/input.txt"), &["render".to_owned()]).unwrap(), "inline missed: callsite budget exceeded\nloop-unroll applied: constant trip count\napplied=1 missed=1\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("render inline maybe uncertain", &["render".to_owned()]).is_err());
    }
}
