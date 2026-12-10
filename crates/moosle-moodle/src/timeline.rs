use moosle_core::{Deadline, Error, Marking, Result};
use serde::Deserialize;

/// One page of `core_calendar_get_action_events_by_timesort`.
#[derive(Deserialize)]
pub(crate) struct TimelinePage {
    #[serde(default)]
    pub events: Vec<TimelineEvent>,
}

/// An action event: something on the user's timeline that needs doing.
#[derive(Deserialize)]
pub(crate) struct TimelineEvent {
    pub id: i64,
    #[serde(default)]
    name: String,
    activityname: Option<String>,
    activitystr: Option<String>,
    #[serde(default)]
    modulename: String,
    #[serde(default)]
    instance: i64,
    #[serde(default)]
    timesort: i64,
    course: Option<EventCourse>,
    action: Option<EventAction>,
    #[serde(default)]
    url: String,
}

/// The course an event belongs to.
#[derive(Deserialize)]
struct EventCourse {
    id: i64,
    #[serde(default)]
    fullname: String,
}

/// What the site asks the user to do about an event.
#[derive(Deserialize)]
struct EventAction {
    #[serde(default)]
    name: String,
}

impl TimelineEvent {
    pub(crate) fn into_deadline(self) -> Result<Deadline> {
        // An assignment's event and the assignment itself are the same deadline.
        let key = if self.modulename == "assign" && self.instance != 0 {
            Deadline::assignment_key(self.instance)
        } else {
            Deadline::event_key(self.id)
        };
        let cmid = url::Url::parse(&self.url).ok().and_then(|u| {
            u.query_pairs()
                .find(|(k, _)| k == "id")
                .and_then(|(_, v)| v.parse().ok())
        });
        if self.timesort == 0 {
            return Err(Error::BadResponse(format!(
                "Timeline event {} has no date.",
                self.id
            )));
        }
        Ok(Deadline {
            key,
            name: self
                .activityname
                .filter(|n| !n.is_empty())
                .unwrap_or(self.name),
            kind: self.activitystr.unwrap_or_default(),
            module: self.modulename,
            cmid,
            course_id: self.course.as_ref().map(|c| c.id),
            course_name: self.course.map(|c| c.fullname).unwrap_or_default(),
            due: self.timesort,
            url: self.url,
            action: self.action.map(|a| a.name).filter(|n| !n.is_empty()),
            submission: None,
            marking: Marking::Local,
            moved: None,
            done: false,
            overdue: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(value: serde_json::Value) -> Deadline {
        serde_json::from_value::<TimelineEvent>(value)
            .unwrap()
            .into_deadline()
            .unwrap()
    }

    #[test]
    fn reads_an_activity_event() {
        let quiz = event(json!({
            "id": 31, "name": "Quiz 3 closes", "activityname": "Quiz 3", "activitystr": "Quiz",
            "modulename": "quiz", "instance": 5, "timesort": 100,
            "course": {"id": 7, "fullname": "Networking"},
            "action": {"name": "Attempt quiz now", "url": "x", "itemcount": 1, "actionable": true},
            "url": "https://school.edu/mod/quiz/view.php?id=88"
        }));
        assert_eq!(quiz.key, "event:31");
        assert_eq!(quiz.name, "Quiz 3");
        assert_eq!(quiz.kind, "Quiz");
        assert_eq!(quiz.cmid, Some(88));
        assert_eq!(quiz.course_id, Some(7));
        assert_eq!(quiz.action.as_deref(), Some("Attempt quiz now"));
    }

    #[test]
    fn an_assignment_event_shares_the_assignment_key() {
        let assign = event(
            json!({"id": 9, "name": "Lab is due", "modulename": "assign", "instance": 4, "timesort": 1}),
        );
        assert_eq!(assign.key, Deadline::assignment_key(4));
        assert_eq!(assign.name, "Lab is due");
    }
}
