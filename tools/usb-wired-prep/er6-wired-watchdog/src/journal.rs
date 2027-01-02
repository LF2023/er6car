use crate::health::Plan;
use std::collections::VecDeque;

const LIMIT: usize = 128;

#[derive(Default)]
pub struct Journal(VecDeque<String>);

impl Journal {
    // Only closed enum names, elapsed time and a boolean cross this boundary.
    pub fn push(&mut self, ms: u64, plan: Plan, dry_run: bool) {
        if self.0.len() == LIMIT {
            self.0.pop_front();
        }
        self.0.push_back(format!(
            r#"{{"ms":{},"state":"{:?}","action":"{:?}","dry_run":{}}}"#,
            ms, plan.state, plan.action, dry_run
        ));
    }

    pub fn latest(&self) -> &str {
        self.0.back().map(String::as_str).unwrap_or("null")
    }

    pub fn json(&self) -> String {
        format!("[{}]", self.0.iter().map(String::as_str).collect::<Vec<_>>().join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::health::{Action, State};

    const PLAN: Plan = Plan { state: State::WiredHealthy, action: Action::None };

    #[test]
    fn empty() { assert_eq!(Journal::default().json(), "[]"); }
    #[test]
    fn stable_json() {
        let mut log = Journal::default();
        log.push(4, PLAN, true);
        assert_eq!(log.json(), r#"[{"ms":4,"state":"WiredHealthy","action":"None","dry_run":true}]"#);
    }
    #[test]
    fn rollover() {
        let mut log = Journal::default();
        for n in 0..300 { log.push(n, PLAN, false); }
        assert_eq!(log.0.len(), 128);
        assert!(log.json().starts_with("[{\"ms\":172,"));
        assert!(log.latest().starts_with("{\"ms\":299,"));
    }
}
