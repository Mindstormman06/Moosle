use moosle_core::{Credentials, Deadline, Error, Marking, Result, SiteUrl};
use serde::Deserialize;

use crate::api::MoodleApi;
use crate::lms::param;

/// A reply listing calendar events: from `core_calendar_get_calendar_events`
/// and `core_calendar_create_calendar_events`.
#[derive(Deserialize)]
struct EventList {
    #[serde(default)]
    events: Vec<CalendarEvent>,
    #[serde(default)]
    warnings: Vec<Warning>,
}

/// One calendar event. Personal tasks are the ones of type "user".
#[derive(Deserialize)]
struct CalendarEvent {
    id: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    eventtype: String,
    #[serde(default)]
    timestart: i64,
}

/// The reply of `core_calendar_get_calendar_export_token`.
#[derive(Deserialize)]
struct ExportToken {
    token: String,
}

/// Why Moodle left something undone.
#[derive(Deserialize)]
struct Warning {
    #[serde(default)]
    message: String,
}

impl CalendarEvent {
    fn into_task(self, site: &SiteUrl) -> Deadline {
        Deadline {
            key: Deadline::task_key(self.id),
            name: self.name,
            kind: "Task".into(),
            module: "user".into(),
            cmid: None,
            course_id: None,
            course_name: String::new(),
            due: self.timestart,
            url: site.endpoint(&format!(
                "calendar/view.php?view=day&time={}",
                self.timestart
            )),
            action: None,
            submission: None,
            marking: Marking::Local,
            moved: None,
            done: false,
            overdue: false,
        }
    }
}

impl MoodleApi {
    pub(crate) async fn tasks(
        &self,
        credentials: &Credentials,
        from: i64,
    ) -> Result<Vec<Deadline>> {
        let params = [
            param("options[userevents]", "1"),
            param("options[siteevents]", "0"),
            param("options[timestart]", &from.to_string()),
        ];
        let list: EventList = self
            .call(credentials, "core_calendar_get_calendar_events", &params)
            .await?;
        Ok(list
            .events
            .into_iter()
            .filter(|e| e.eventtype == "user")
            .map(|e| e.into_task(&credentials.site))
            .collect())
    }

    pub(crate) async fn add_task(
        &self,
        credentials: &Credentials,
        name: &str,
        due: i64,
    ) -> Result<Deadline> {
        let params = [
            param("events[0][name]", name),
            param("events[0][eventtype]", "user"),
            param("events[0][timestart]", &due.to_string()),
        ];
        let list: EventList = self
            .call(credentials, "core_calendar_create_calendar_events", &params)
            .await?;
        match list.events.into_iter().next() {
            Some(event) => Ok(event.into_task(&credentials.site)),
            None => Err(Error::Remote(
                list.warnings
                    .into_iter()
                    .map(|w| w.message)
                    .find(|m| !m.is_empty())
                    .unwrap_or_else(|| "The site didn't add the task.".into()),
            )),
        }
    }

    // Recent and upcoming events of every kind, as the site's own export page
    // offers for subscribing.
    pub(crate) async fn calendar_export(
        &self,
        credentials: &Credentials,
        user_id: i64,
    ) -> Result<String> {
        let reply: ExportToken = self
            .call(credentials, "core_calendar_get_calendar_export_token", &[])
            .await?;
        let mut link = url::Url::parse(&credentials.site.endpoint("calendar/export_execute.php"))
            .map_err(|e| {
            Error::BadResponse(format!(
                "The site's address can't make a calendar link: {e}"
            ))
        })?;
        link.query_pairs_mut()
            .append_pair("userid", &user_id.to_string())
            .append_pair("authtoken", &reply.token)
            .append_pair("preset_what", "all")
            .append_pair("preset_time", "recentupcoming");
        Ok(link.into())
    }

    pub(crate) async fn remove_task(&self, credentials: &Credentials, id: i64) -> Result<()> {
        let params = [
            param("events[0][eventid]", &id.to_string()),
            param("events[0][repeat]", "0"),
        ];
        // The reply is null on success; failures arrive as exceptions.
        let _: Option<serde_json::Value> = self
            .call(credentials, "core_calendar_delete_calendar_events", &params)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keeps_only_the_users_own_events() {
        let list: EventList = serde_json::from_value(json!({"events": [
            {"id": 4, "name": "Study for midterm", "eventtype": "user", "timestart": 100},
            {"id": 5, "name": "Lab due", "eventtype": "due", "timestart": 200}
        ]}))
        .unwrap();
        let site = SiteUrl::parse("https://school.edu").unwrap();
        let tasks: Vec<Deadline> = list
            .events
            .into_iter()
            .filter(|e| e.eventtype == "user")
            .map(|e| e.into_task(&site))
            .collect();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].key, "task:4");
        assert_eq!(
            tasks[0].url,
            "https://school.edu/calendar/view.php?view=day&time=100"
        );
        assert_eq!(Deadline::task_id(&tasks[0].key), Some(4));
    }
}
