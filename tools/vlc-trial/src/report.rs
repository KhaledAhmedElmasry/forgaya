use std::fmt;

/// What came out of one check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Passed(String),
    Failed(String),
    NotRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub question: &'static str,
    pub outcome: Outcome,
}

/// The answers to every question of the trial, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub checks: Vec<Check>,
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (number, check) in (1..).zip(&self.checks) {
            let (mark, detail) = match &check.outcome {
                Outcome::Passed(detail) => ("PASS", detail.as_str()),
                Outcome::Failed(detail) => ("FAIL", detail.as_str()),
                Outcome::NotRun => ("SKIP", "an earlier check failed"),
            };
            writeln!(f, "{number}. {mark}  {}", check.question)?;
            writeln!(f, "         {detail}")?;
        }
        Ok(())
    }
}
