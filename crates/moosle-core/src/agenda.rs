use crate::assignment::Assignment;

const SECONDS_PER_DAY: i64 = 86_400;

/// The rules for which assignments belong on the user's upcoming list.
///
/// Holds the current time and how many days overdue work stays visible.
/// Everything due in the future is listed; overdue work is listed only while it
/// is inside the window and not yet submitted or graded.
#[derive(Debug, Clone, Copy)]
pub struct Agenda {
    now: i64,
    overdue_window: i64,
}

impl Agenda {
    pub fn new(now: i64, overdue_window_days: i64) -> Self {
        Self {
            now,
            overdue_window: overdue_window_days * SECONDS_PER_DAY,
        }
    }

    pub fn now(&self) -> i64 {
        self.now
    }

    pub fn may_include(&self, assignment: &Assignment) -> bool {
        assignment.due != 0 && assignment.due >= self.now - self.overdue_window
    }

    pub fn finish(&self, assignments: Vec<Assignment>) -> Vec<Assignment> {
        let mut list: Vec<Assignment> = assignments
            .into_iter()
            .filter(|a| self.may_include(a))
            .map(|a| Assignment {
                overdue: a.due < self.now,
                ..a
            })
            .filter(|a| !a.overdue || !a.submission.is_done())
            .collect();
        list.sort_by_key(|a| a.due);
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assignment::{Submission, SubmissionStatus};

    fn assignment(id: i64, due: i64, status: SubmissionStatus) -> Assignment {
        Assignment {
            id,
            cmid: id,
            name: format!("a{id}"),
            course_id: 1,
            course_name: "c".into(),
            course_shortname: "c".into(),
            due,
            url: String::new(),
            submission: Submission {
                status,
                graded: false,
            },
            overdue: false,
        }
    }

    #[test]
    fn lists_future_work_and_unsubmitted_recent_overdue_work() {
        let now = 1_000_000;
        let agenda = Agenda::new(now, 14);
        let list = agenda.finish(vec![
            assignment(1, now + 500, SubmissionStatus::Submitted),
            assignment(2, now - 100, SubmissionStatus::New),
            assignment(3, now - 100, SubmissionStatus::Submitted),
            assignment(4, now - 20 * SECONDS_PER_DAY, SubmissionStatus::New),
            assignment(5, 0, SubmissionStatus::New),
            assignment(6, now + 50, SubmissionStatus::Draft),
        ]);
        let ids: Vec<i64> = list.iter().map(|a| a.id).collect();
        assert_eq!(ids, vec![2, 6, 1]);
        assert!(list[0].overdue);
        assert!(!list[1].overdue);
    }
}
