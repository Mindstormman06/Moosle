use moosle_core::{plain_text, Alert, AlertKind, Credentials, FeedItem, Result};
use serde::Deserialize;

use crate::api::MoodleApi;
use crate::lms::param;

const NEWEST: &str = "20";

/// The reply of `message_popup_get_popup_notifications`.
#[derive(Deserialize)]
struct NotificationList {
    #[serde(default)]
    notifications: Vec<Notification>,
}

/// One notification. `component` and `eventtype` say what it's about, such
/// as `mod_forum` for a post.
#[derive(Deserialize)]
struct Notification {
    id: i64,
    #[serde(default)]
    subject: String,
    #[serde(default)]
    smallmessage: String,
    contexturl: Option<String>,
    #[serde(default)]
    component: String,
    #[serde(default)]
    eventtype: String,
}

/// The reply of `core_message_get_messages`.
#[derive(Deserialize)]
struct MessageList {
    #[serde(default)]
    messages: Vec<Message>,
}

/// One message to the user.
#[derive(Deserialize)]
struct Message {
    id: i64,
    #[serde(default)]
    userfromfullname: String,
    #[serde(default)]
    smallmessage: String,
    #[serde(default)]
    text: String,
}

impl Notification {
    fn kind(&self) -> AlertKind {
        let event = self.eventtype.as_str();
        match self.component.as_str() {
            "mod_forum" => AlertKind::Post,
            _ if event.contains("grade") || event.contains("grading") => AlertKind::Grade,
            "mod_assign" if event == "assign_notification" => AlertKind::Grade,
            _ => AlertKind::Site,
        }
    }

    fn into_item(self) -> FeedItem {
        let title = plain_text(&self.subject);
        let body = plain_text(&self.smallmessage);
        FeedItem {
            id: self.id,
            alert: Alert {
                kind: self.kind(),
                body: if body == title { String::new() } else { body },
                title,
                url: self.contexturl.filter(|u| !u.is_empty()),
            },
        }
    }
}

impl Message {
    fn into_item(self, inbox: &str) -> FeedItem {
        let text = if self.smallmessage.is_empty() {
            self.text
        } else {
            self.smallmessage
        };
        FeedItem {
            id: self.id,
            alert: Alert {
                kind: AlertKind::Message,
                title: format!("Message from {}", self.userfromfullname),
                body: plain_text(&text),
                url: Some(inbox.to_string()),
            },
        }
    }
}

impl MoodleApi {
    pub(crate) async fn feed(
        &self,
        credentials: &Credentials,
        user_id: i64,
    ) -> Result<Vec<FeedItem>> {
        let params = [
            param("useridto", &user_id.to_string()),
            param("newestfirst", "1"),
            param("limit", NEWEST),
            param("offset", "0"),
        ];
        let list: NotificationList = self
            .call(
                credentials,
                "message_popup_get_popup_notifications",
                &params,
            )
            .await?;
        Ok(list
            .notifications
            .into_iter()
            .map(Notification::into_item)
            .collect())
    }

    pub(crate) async fn unread_messages(
        &self,
        credentials: &Credentials,
        user_id: i64,
    ) -> Result<Vec<FeedItem>> {
        let params = [
            param("useridto", &user_id.to_string()),
            param("useridfrom", "0"),
            param("type", "conversations"),
            param("read", "0"),
            param("newestfirst", "1"),
            param("limitfrom", "0"),
            param("limitnum", NEWEST),
        ];
        let list: MessageList = self
            .call(credentials, "core_message_get_messages", &params)
            .await?;
        let inbox = credentials.site.endpoint("message/index.php");
        Ok(list
            .messages
            .into_iter()
            .map(|m| m.into_item(&inbox))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn kind(component: &str, eventtype: &str) -> AlertKind {
        let n: Notification = serde_json::from_value(json!({
            "id": 1, "component": component, "eventtype": eventtype
        }))
        .unwrap();
        n.kind()
    }

    #[test]
    fn sorts_notifications_by_what_they_are_about() {
        assert_eq!(kind("mod_forum", "posts"), AlertKind::Post);
        assert_eq!(kind("moodle", "gradenotifications"), AlertKind::Grade);
        assert_eq!(kind("mod_assign", "assign_notification"), AlertKind::Grade);
        assert_eq!(
            kind("mod_quiz", "attempt_grading_complete"),
            AlertKind::Grade
        );
        assert_eq!(kind("moodle", "badgerecipientnotice"), AlertKind::Site);
    }

    #[test]
    fn a_notification_reads_as_plain_text() {
        let n: Notification = serde_json::from_value(json!({
            "id": 7, "subject": "Grade &amp; feedback", "smallmessage": "<p>Lab 6 was graded</p>",
            "contexturl": "https://school.edu/mod/assign/view.php?id=5",
            "component": "mod_assign", "eventtype": "assign_notification"
        }))
        .unwrap();
        let item = n.into_item();
        assert_eq!(item.alert.title, "Grade & feedback");
        assert_eq!(item.alert.body, "Lab 6 was graded");
    }
}
