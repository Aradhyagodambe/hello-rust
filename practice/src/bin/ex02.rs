/*Exercise 2: Project Hours Tracker
Topic: Struct methods (impl), associated constructors (Self), immutable vs. mutable borrowing (&self vs. &mut self), and ownership transfer — Chapters 4–5.3.

Problem:

Track billable hours logged against a project's budget:

A new Project starts with logged_hours set to 0.

remaining_hours returns how many hours are left in the budget.

log_hours adds hours to logged_hours and returns true only if hours is greater than 0 and fits within the remaining budget. Otherwise, it leaves logged_hours unchanged and returns false.

Notice that using u32 in Rust already rules out negative numbers at compile time, unlike Python's int.

Contract (practice/src/bin/ex02.rs):

struct Project with fields:

name: String

budget_hours: u32

logged_hours: u32

impl Project with:

fn new(name: String, budget_hours: u32) -> Self

fn remaining_hours(&self) -> u32

fn log_hours(&mut self, hours: u32) -> bool

Include a fn main() so the binary compiles. Exercise Project::new, log_hours, remaining_hours, and read project.name in main (or add #![allow(dead_code)] at the top) so cargo clippy -p practice --bin ex02 stays warning-free.

Edge Cases:

Logging 0 hours returns false and does not change logged_hours.

Logging the exact remaining budget succeeds (true) and leaves 0 hours remaining.

Attempting to log more than the remaining budget returns false and leaves logged_hours unchanged.

A project created with a 0-hour budget rejects any log_hours call (false).

Calling log_hours multiple times accumulates correctly even if a rejected call happens in between. */

#[derive(Debug)]
struct Project {
    name: String,
    budget_hours: u32,
    logged_hours: u32,
}

impl Project {
    fn new(name: String, budget_hours: u32) -> Self {
        Self {
            name,
            budget_hours,
            logged_hours: 0,
        }
    }
    fn remaining_hours(&self) -> u32 {
        self.budget_hours - self.logged_hours
    }
    fn log_hours(&mut self, hours: u32) -> bool {
        if hours == 0 || hours > self.remaining_hours() {
            return false;
        }
        self.logged_hours += hours;
        true
    }
}

fn main() {
    let mut project = Project::new(String::from("Test_prod"), 50);

    let total_logged = project.log_hours(10);
    let remaining = project.remaining_hours();

    println!("project: {}", project.name);
    println!("logged: {total_logged}");
    println!("remaining: {remaining}");
    println!("full struct: {project:#?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_starts_with_zero_logged_hours() {
        let project = Project::new(String::from("API Migration"), 40);

        assert_eq!(project.name, "API Migration");
        assert_eq!(project.budget_hours, 40);
        assert_eq!(project.logged_hours, 0);
        assert_eq!(project.remaining_hours(), 40);
    }

    #[test]
    fn log_hours_accumulates_within_budget() {
        let mut project = Project::new(String::from("Billing Revamp"), 40);

        assert!(project.log_hours(12));
        assert_eq!(project.logged_hours, 12);
        assert_eq!(project.remaining_hours(), 28);

        assert!(project.log_hours(8));
        assert_eq!(project.logged_hours, 20);
        assert_eq!(project.remaining_hours(), 20);
    }

    #[test]
    fn log_hours_allows_exact_budget_fill() {
        let mut project = Project::new(String::from("Audit"), 10);

        assert!(project.log_hours(10));
        assert_eq!(project.logged_hours, 10);
        assert_eq!(project.remaining_hours(), 0);
    }

    #[test]
    fn log_hours_rejects_over_budget_without_modifying_state() {
        let mut project = Project::new(String::from("Dashboard"), 10);

        assert!(project.log_hours(6));
        assert!(!project.log_hours(5));
        assert_eq!(project.logged_hours, 6);
        assert_eq!(project.remaining_hours(), 4);
    }

    #[test]
    fn log_hours_rejects_zero_hours() {
        let mut project = Project::new(String::from("Onboarding"), 10);

        assert!(!project.log_hours(0));
        assert_eq!(project.logged_hours, 0);
        assert_eq!(project.remaining_hours(), 10);
    }

    #[test]
    fn zero_budget_project_rejects_all_logging() {
        let mut project = Project::new(String::from("Frozen Project"), 0);

        assert_eq!(project.remaining_hours(), 0);
        assert!(!project.log_hours(1));
        assert!(!project.log_hours(0));
        assert_eq!(project.logged_hours, 0);
    }
}
