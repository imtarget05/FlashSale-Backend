use std::io::{self, BufRead};
use std::process::ExitCode;

#[derive(Debug, PartialEq)]
struct Counts {
    create: u64,
    refund: u64,
}

fn parse(line: &str) -> Option<(Counts, Counts)> {
    let mut fields = line.split('\t');
    let refund = match fields.next()? {
        "Succeeded" => 0,
        "Refunded" => 1,
        _ => return None,
    };
    let actual = Counts {
        create: fields.next()?.parse().ok()?,
        refund: fields.next()?.parse().ok()?,
    };
    if fields.next().is_some() {
        return None;
    }
    Some((Counts { create: 1, refund }, actual))
}

fn audit(input: impl BufRead) -> Result<bool, String> {
    let mut checked = 0;
    let mut violations = 0;
    for (offset, line) in input.lines().enumerate() {
        let number = offset + 1;
        let line = line.map_err(|error| format!("line {number}: cannot read input: {error}"))?;
        let (expected, actual) = parse(&line).ok_or_else(|| {
            format!("line {number}: expected Succeeded or Refunded and two unsigned counts")
        })?;
        checked += 1;
        if actual != expected {
            violations += 1;
            eprintln!(
                "line {number}: expected create={} refund={}, got create={} refund={}",
                expected.create, expected.refund, actual.create, actual.refund
            );
        }
    }
    if checked == 0 {
        return Err("empty snapshot: no eligible payments to audit".into());
    }
    println!("checked={checked} violations={violations}");
    Ok(violations == 0)
}

fn main() -> ExitCode {
    if std::env::args_os().len() != 1 {
        eprintln!("usage: outbox-audit < snapshot.tsv");
        return ExitCode::from(2);
    }
    match audit(io::stdin().lock()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
