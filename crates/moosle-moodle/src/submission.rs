use moosle_core::{plain_text, HandedIn, HandedInFile, SubmissionRules};
use serde::Deserialize;

use crate::markdown::html_to_markdown;
use crate::nullable::or_default;
use crate::wire::submission_status;

// Moodle's text formats, as an online text submission records them.
const FORMAT_HTML: i64 = 1;

/// The reply of `mod_assign_get_assignments` for one course, with what each
/// assignment accepts.
#[derive(Deserialize)]
pub(crate) struct RulesList {
    #[serde(default, deserialize_with = "or_default")]
    pub courses: Vec<RulesCourse>,
}

/// A course in a [`RulesList`].
#[derive(Deserialize)]
pub(crate) struct RulesCourse {
    #[serde(default, deserialize_with = "or_default")]
    pub assignments: Vec<AssignmentRules>,
}

/// One assignment in a [`RulesCourse`], with its settings.
#[derive(Deserialize)]
pub(crate) struct AssignmentRules {
    pub id: i64,
    pub cmid: i64,
    #[serde(default, deserialize_with = "or_default")]
    pub name: String,
    #[serde(default, deserialize_with = "or_default")]
    pub intro: String,
    #[serde(default, deserialize_with = "or_default")]
    pub duedate: i64,
    #[serde(default, deserialize_with = "or_default")]
    pub cutoffdate: i64,
    #[serde(default, deserialize_with = "or_default")]
    submissiondrafts: i64,
    #[serde(default, deserialize_with = "or_default")]
    requiresubmissionstatement: i64,
    #[serde(default, deserialize_with = "or_default")]
    submissionstatement: String,
    #[serde(default, deserialize_with = "or_default")]
    configs: Vec<Config>,
}

/// One setting of an assignment's submission plugins, such as the file
/// plugin's `maxfilesubmissions`.
#[derive(Deserialize)]
struct Config {
    #[serde(default, deserialize_with = "or_default")]
    plugin: String,
    #[serde(default, deserialize_with = "or_default")]
    subtype: String,
    #[serde(default, deserialize_with = "or_default")]
    name: String,
    #[serde(default, deserialize_with = "or_default")]
    value: String,
}

impl AssignmentRules {
    pub(crate) fn rules(&self) -> SubmissionRules {
        let setting = |plugin: &str, name: &str| {
            self.configs
                .iter()
                .find(|c| c.subtype == "assignsubmission" && c.plugin == plugin && c.name == name)
                .map(|c| c.value.trim())
                .unwrap_or_default()
        };
        let on = |plugin: &str, name: &str| setting(plugin, name) == "1";
        let number = |plugin: &str, name: &str| setting(plugin, name).parse::<u64>().unwrap_or(0);
        let count =
            |plugin: &str, name: &str| u32::try_from(number(plugin, name)).unwrap_or(u32::MAX);
        let statement = plain_text(&self.submissionstatement);
        SubmissionRules {
            files: on("file", "enabled"),
            max_files: count("file", "maxfilesubmissions"),
            max_bytes: number("file", "maxsubmissionsizebytes"),
            file_types: setting("file", "filetypeslist")
                .split([',', ';', ' '])
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_lowercase)
                .collect(),
            online_text: on("onlinetext", "enabled"),
            word_limit: if on("onlinetext", "wordlimitenabled") {
                count("onlinetext", "wordlimit")
            } else {
                0
            },
            drafts: self.submissiondrafts == 1,
            statement: (self.requiresubmissionstatement == 1).then(|| {
                if statement.is_empty() {
                    "This submission is my own work.".to_owned()
                } else {
                    statement
                }
            }),
        }
    }
}

/// The reply of `mod_assign_get_submission_status`, asked for raw so the
/// online text comes in the format it was written in.
#[derive(Deserialize)]
pub(crate) struct StatusReply {
    lastattempt: Option<Attempt>,
}

/// The user's latest attempt in a [`StatusReply`].
#[derive(Deserialize)]
struct Attempt {
    submission: Option<Entry>,
    teamsubmission: Option<Entry>,
    #[serde(default, deserialize_with = "or_default")]
    canedit: bool,
    #[serde(default, deserialize_with = "or_default")]
    cansubmit: bool,
    gradingstatus: Option<String>,
}

/// A personal or team submission in an [`Attempt`].
#[derive(Deserialize)]
struct Entry {
    status: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    timemodified: i64,
    #[serde(default, deserialize_with = "or_default")]
    plugins: Vec<Plugin>,
}

/// What one submission plugin holds: files for "file", text for "onlinetext".
#[derive(Deserialize)]
struct Plugin {
    #[serde(rename = "type", default, deserialize_with = "or_default")]
    kind: String,
    #[serde(default, deserialize_with = "or_default")]
    fileareas: Vec<FileArea>,
    #[serde(default, deserialize_with = "or_default")]
    editorfields: Vec<EditorField>,
}

/// A file area of a [`Plugin`].
#[derive(Deserialize)]
struct FileArea {
    #[serde(default, deserialize_with = "or_default")]
    files: Vec<WireFile>,
}

/// A file in a [`FileArea`].
#[derive(Deserialize)]
struct WireFile {
    #[serde(default, deserialize_with = "or_default")]
    filename: String,
    #[serde(default, deserialize_with = "or_default")]
    filesize: u64,
    #[serde(default, deserialize_with = "or_default")]
    fileurl: String,
    #[serde(default, deserialize_with = "or_default")]
    timemodified: i64,
    #[serde(default, deserialize_with = "or_default")]
    mimetype: String,
}

/// A text field of a [`Plugin`].
#[derive(Deserialize)]
struct EditorField {
    #[serde(default, deserialize_with = "or_default")]
    text: String,
    #[serde(default, deserialize_with = "or_default")]
    format: i64,
}

impl From<StatusReply> for HandedIn {
    fn from(reply: StatusReply) -> Self {
        let attempt = reply.lastattempt;
        let graded = attempt
            .as_ref()
            .is_some_and(|a| a.gradingstatus.as_deref() == Some("graded"));
        let (can_edit, can_submit) = attempt
            .as_ref()
            .map_or((false, false), |a| (a.canedit, a.cansubmit));
        let entry = attempt.and_then(|a| a.submission.or(a.teamsubmission));
        let status = submission_status(entry.as_ref().and_then(|e| e.status.as_deref()));
        let (modified, plugins) = entry.map_or((0, Vec::new()), |e| (e.timemodified, e.plugins));
        let mut files = Vec::new();
        let mut text = String::new();
        for plugin in plugins {
            match plugin.kind.as_str() {
                "file" => {
                    files.extend(plugin.fileareas.into_iter().flat_map(|a| a.files).map(|f| {
                        HandedInFile {
                            name: f.filename,
                            size: f.filesize,
                            modified: f.timemodified,
                            url: f.fileurl,
                            mime: f.mimetype,
                        }
                    }))
                }
                "onlinetext" => {
                    if let Some(field) = plugin.editorfields.into_iter().next() {
                        text = if field.format == FORMAT_HTML {
                            html_to_markdown(&field.text)
                        } else {
                            field.text
                        };
                    }
                }
                _ => {}
            }
        }
        HandedIn {
            status,
            graded,
            files,
            text,
            modified,
            can_edit,
            can_submit,
        }
    }
}

#[cfg(test)]
mod tests;
