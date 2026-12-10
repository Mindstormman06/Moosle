use crate::deadline::Deadline;

const SECONDS_PER_DAY: i64 = 86_400;

/// The rules for what belongs on the user's list of deadlines.
///
/// Holds the current time and how many days overdue work stays visible.
/// Everything due in the future is listed; overdue work is listed only while it
/// is inside the window and not yet done.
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

    // The earliest due time still listed.
    pub fn start(&self) -> i64 {
        self.now - self.overdue_window
    }

    pub fn may_include(&self, deadline: &Deadline) -> bool {
        deadline.due != 0 && deadline.due >= self.start()
    }

    pub fn finish(&self, deadlines: Vec<Deadline>) -> Vec<Deadline> {
        let mut list: Vec<Deadline> = deadlines
            .into_iter()
            .filter(|d| self.may_include(d))
            .map(|d| Deadline {
                overdue: d.due < self.now,
                ..d
            })
            .filter(|d| !d.overdue || !d.done)
            .collect();
        list.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| a.key.cmp(&b.key)));
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deadline(id: i64, due: i64, done: bool) -> Deadline {
        Deadline {
            key: Deadline::event_key(id),
            name: format!("d{id}"),
            kind: "Quiz".into(),
            module: "quiz".into(),
            cmid: Some(id),
            course_id: Some(1),
            course_name: "c".into(),
            due,
            url: String::new(),
            action: None,
            submission: None,
            marking: crate::deadline::Marking::Local,
            moved: None,
            done,
            overdue: false,
        }
    }

    #[test]
    fn lists_future_work_and_recent_overdue_work_not_yet_done() {
        let now = 1_000_000;
        let agenda = Agenda::new(now, 14);
        let list = agenda.finish(vec![
            deadline(1, now + 500, true),
            deadline(2, now - 100, false),
            deadline(3, now - 100, true),
            deadline(4, now - 20 * SECONDS_PER_DAY, false),
            deadline(5, 0, false),
            deadline(6, now + 50, false),
        ]);
        let names: Vec<&str> = list.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["d2", "d6", "d1"]);
        assert!(list[0].overdue);
        assert!(!list[1].overdue);
    }
}
