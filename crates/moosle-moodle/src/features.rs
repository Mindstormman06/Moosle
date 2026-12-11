use std::collections::HashSet;

use moosle_core::Features;

use crate::wire::{Named, Setting};

// Each feature needs every function listed for it; manual completion also
// needs completion tracking turned on for the site.
pub(crate) fn features(functions: &[Named], settings: &[Setting]) -> Features {
    let offered: HashSet<&str> = functions.iter().map(|f| f.name.as_str()).collect();
    let has = |names: &[&str]| names.iter().all(|n| offered.contains(n));
    let enabled = |name: &str| settings.iter().any(|s| s.name == name && s.value != 0);
    Features {
        assignments: has(&["mod_assign_get_assignments"]),
        submission_status: has(&["mod_assign_get_submission_status"]),
        submitting: has(&[
            "mod_assign_save_submission",
            "mod_assign_submit_for_grading",
        ]),
        timeline: has(&["core_calendar_get_action_events_by_timesort"]),
        manual_completion: enabled("enablecompletion")
            && has(&[
                "core_completion_get_activities_completion_status",
                "core_completion_update_activity_completion_status_manually",
            ]),
        calendar_events: has(&[
            "core_calendar_get_calendar_events",
            "core_calendar_create_calendar_events",
            "core_calendar_delete_calendar_events",
        ]),
        calendar_export: has(&["core_calendar_get_calendar_export_token"]),
        notifications: has(&["message_popup_get_popup_notifications"]),
        messages: has(&["core_message_get_messages"]),
        grades: has(&["gradereport_overview_get_course_grades"]),
        recent_grades: has(&["gradereport_user_get_grade_items"]),
        announcements: has(&[
            "mod_forum_get_forums_by_courses",
            "mod_forum_get_forum_discussions",
        ]),
        course_contents: has(&["core_course_get_contents"]),
        autologin: has(&["tool_mobile_get_autologin_key"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(names: &[&str]) -> Vec<Named> {
        names
            .iter()
            .map(|n| Named {
                name: n.to_string(),
            })
            .collect()
    }

    #[test]
    fn needs_every_function_of_a_feature() {
        let offered = named(&[
            "mod_assign_get_assignments",
            "mod_assign_save_submission",
            "core_completion_get_activities_completion_status",
            "core_completion_update_activity_completion_status_manually",
        ]);
        let found = features(&offered, &[]);
        assert!(found.assignments);
        assert!(
            !found.submitting,
            "submitting also needs mod_assign_submit_for_grading"
        );
        assert!(!found.manual_completion, "completion tracking is off");
        let on = [Setting {
            name: "enablecompletion".into(),
            value: 1,
        }];
        assert!(features(&offered, &on).manual_completion);
        assert_eq!(features(&[], &[]), Features::default());
    }
}
