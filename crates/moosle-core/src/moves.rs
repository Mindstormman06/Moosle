use serde::{Deserialize, Serialize};

use crate::deadline::Deadline;

// How long a moved deadline shows where it was due before.
const SHOWN_FOR: i64 = 3 * 86_400;

/// A due date the site changed: when the deadline was due before, and when
/// Moosle noticed the change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DueChange {
    pub from: i64,
    pub noticed: i64,
}

// Compares a fresh list with the previous one and notes each deadline whose
// due date changed, returning the ones that changed now. A note from an
// earlier sync is kept until it is a few days old. Personal tasks are left
// out, since only the user changes those.
pub fn note_moves(previous: &[Deadline], current: &mut [Deadline], now: i64) -> Vec<Deadline> {
    let mut moved_now = Vec::new();
    for deadline in current.iter_mut() {
        if Deadline::task_id(&deadline.key).is_some() {
            continue;
        }
        let Some(before) = previous.iter().find(|p| p.key == deadline.key) else {
            continue;
        };
        if before.due != deadline.due {
            deadline.moved = Some(DueChange {
                from: before.due,
                noticed: now,
            });
            moved_now.push(deadline.clone());
        } else {
            deadline.moved = before.moved.filter(|m| now - m.noticed < SHOWN_FOR);
        }
    }
    moved_now
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deadline::Marking;

    fn deadline(key: &str, due: i64) -> Deadline {
        Deadline {
            key: key.into(),
            name: key.into(),
            kind: String::new(),
            module: String::new(),
            cmid: None,
            course_id: None,
            course_name: String::new(),
            due,
            url: String::new(),
            action: None,
            submission: None,
            marking: Marking::Local,
            moved: None,
            done: false,
            overdue: false,
        }
    }

    #[test]
    fn notes_a_changed_due_date_and_keeps_the_note_for_a_while() {
        let previous = [
            deadline("assign:1", 100),
            deadline("event:2", 200),
            deadline("task:3", 300),
        ];
        let mut current = [
            deadline("assign:1", 150),
            deadline("event:2", 200),
            deadline("task:3", 350),
            deadline("event:4", 400),
        ];
        let moved = note_moves(&previous, &mut current, 1_000);
        assert_eq!(moved.len(), 1);
        assert_eq!(
            current[0].moved,
            Some(DueChange {
                from: 100,
                noticed: 1_000
            })
        );
        assert!(current[1..].iter().all(|d| d.moved.is_none()));

        let previous = current.clone();
        let mut again = current.clone();
        assert!(note_moves(&previous, &mut again, 1_000 + SHOWN_FOR - 1).is_empty());
        assert!(again[0].moved.is_some());
        note_moves(&previous, &mut again, 1_000 + SHOWN_FOR);
        assert!(again[0].moved.is_none());
    }
}
