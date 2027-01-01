/* Exercise 1: Employee Access Level
Topic: Structs, enums, match / conditionals, and immutable borrowing (&T) — Chapters 3–6.3.

Problem:

Determine an employee's system access level from their account record:

If the employee is inactive (active == false), access is always Revoked, regardless of role.

If active and role is "admin" or "lead", access is Admin.

If active and role is "engineer" or "analyst", access is Standard.

Any other active role falls back to Guest.

Contract (practice/src/bin/ex01.rs):

struct Employee with fields:

role: String

active: bool

enum AccessLevel with #[derive(Debug, PartialEq)] and unit variants:

Admin, Standard, Guest, Revoked

fn get_access_level(employee: &Employee) -> AccessLevel

Include a fn main() so the binary compiles. Calling get_access_level once in main (or putting #![allow(dead_code)] at the top while you test) will keep cargo clippy --bin ex01 free of unused-code warnings.

Edge Cases:

Inactive employee with an "admin" role still gets Revoked.

Unknown or empty role ("") on an active employee gets Guest.

Role matching is case-sensitive ("Admin" is not "admin", so it gets Guest).

Calling get_access_level(&emp) must leave emp usable afterward.  */

struct Employee {
    role: String,
    active: bool,
}

#[derive(Debug, PartialEq)]
enum AccessLevel {
    Admin,
    Standard,
    Guest,
    Revoked,
}

fn get_access_level(employee: &Employee) -> AccessLevel {
    if !employee.active {
        return AccessLevel::Revoked;
    }

    match employee.role.as_str() {
        "admin" | "lead" => AccessLevel::Admin,
        "engineer" | "analyst" => AccessLevel::Standard,
        _ => AccessLevel::Guest,
    }
}
fn main() {
    let user1 = Employee {
        active: true,
        role: String::new(),
    };

    let access = get_access_level(&user1);

    println!("{access:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_admin_and_lead_get_admin_access() {
        let admin = Employee {
            role: String::from("admin"),
            active: true,
        };
        let lead = Employee {
            role: String::from("lead"),
            active: true,
        };

        assert_eq!(get_access_level(&admin), AccessLevel::Admin);
        assert_eq!(get_access_level(&lead), AccessLevel::Admin);
    }

    #[test]
    fn active_engineer_and_analyst_get_standard_access() {
        let engineer = Employee {
            role: String::from("engineer"),
            active: true,
        };
        let analyst = Employee {
            role: String::from("analyst"),
            active: true,
        };

        assert_eq!(get_access_level(&engineer), AccessLevel::Standard);
        assert_eq!(get_access_level(&analyst), AccessLevel::Standard);
    }

    #[test]
    fn active_unknown_or_empty_role_gets_guest_access() {
        let intern = Employee {
            role: String::from("intern"),
            active: true,
        };
        let empty = Employee {
            role: String::new(),
            active: true,
        };

        assert_eq!(get_access_level(&intern), AccessLevel::Guest);
        assert_eq!(get_access_level(&empty), AccessLevel::Guest);
    }

    #[test]
    fn role_matching_is_case_sensitive() {
        let upper = Employee {
            role: String::from("Admin"),
            active: true,
        };

        assert_eq!(get_access_level(&upper), AccessLevel::Guest);
    }

    #[test]
    fn inactive_employee_always_gets_revoked() {
        let inactive_admin = Employee {
            role: String::from("admin"),
            active: false,
        };
        let inactive_unknown = Employee {
            role: String::new(),
            active: false,
        };

        assert_eq!(get_access_level(&inactive_admin), AccessLevel::Revoked);
        assert_eq!(get_access_level(&inactive_unknown), AccessLevel::Revoked);
    }

    #[test]
    fn employee_remains_usable_after_borrowing() {
        let emp = Employee {
            role: String::from("engineer"),
            active: true,
        };

        assert_eq!(get_access_level(&emp), AccessLevel::Standard);
        assert_eq!(emp.role, "engineer");
    }
}
