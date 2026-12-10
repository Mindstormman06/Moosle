use std::sync::Mutex;

use futures::executor::block_on;
use moosle_core::{
    Assignment, Course, Credentials, Error, Lms, Result, SavedSession, SessionStore, SiteUrl,
    Submission, SubmissionStatus, Token, User,
};

use crate::clock::unix_now;
use crate::Moosle;

/// An in-memory LMS with one user, one course and two assignments.
struct FakeLms {
    expired: Mutex<bool>,
}

/// An in-memory session store.
#[derive(Default)]
struct FakeStore {
    saved: Mutex<Option<SavedSession>>,
}

impl FakeLms {
    fn check(&self, credentials: &Credentials) -> Result<()> {
        if *self.expired.lock().unwrap() || credentials.token.expose() != "good" {
            return Err(Error::session_expired());
        }
        Ok(())
    }
}

impl Lms for FakeLms {
    async fn login(&self, _site: &SiteUrl, _username: &str, password: &str) -> Result<Token> {
        match password {
            "pw" => Ok(Token::new("good")),
            _ => Err(Error::InvalidLogin("Invalid login".into())),
        }
    }

    async fn user(&self, credentials: &Credentials) -> Result<User> {
        self.check(credentials)?;
        Ok(User {
            id: 2,
            fullname: "Student".into(),
            username: "s".into(),
            picture: String::new(),
            sitename: "Site".into(),
            release: "5".into(),
        })
    }

    async fn courses(&self, credentials: &Credentials) -> Result<Vec<Course>> {
        self.check(credentials)?;
        Ok(vec![Course {
            id: 1,
            fullname: "C".into(),
            shortname: "C".into(),
            category: String::new(),
            progress: None,
            url: String::new(),
        }])
    }

    async fn assignments(
        &self,
        credentials: &Credentials,
        _courses: &[Course],
    ) -> Result<Vec<Assignment>> {
        self.check(credentials)?;
        let now = unix_now();
        Ok(vec![assignment(1, now + 3600), assignment(2, now - 3600)])
    }

    async fn submission(
        &self,
        credentials: &Credentials,
        assignment: &Assignment,
    ) -> Result<Submission> {
        self.check(credentials)?;
        match assignment.id {
            2 => Err(Error::Network("flaky".into())),
            _ => Ok(Submission {
                status: SubmissionStatus::Draft,
                graded: false,
            }),
        }
    }
}

impl SessionStore for FakeStore {
    fn load(&self) -> Result<Option<SavedSession>> {
        Ok(self.saved.lock().unwrap().clone())
    }

    fn save(&self, session: &SavedSession) -> Result<()> {
        *self.saved.lock().unwrap() = Some(session.clone());
        Ok(())
    }

    fn forget_token(&self) -> Result<()> {
        if let Some(saved) = self.saved.lock().unwrap().as_mut() {
            saved.token = None;
        }
        Ok(())
    }
}

fn assignment(id: i64, due: i64) -> Assignment {
    Assignment {
        id,
        cmid: id,
        name: format!("a{id}"),
        course_id: 1,
        course_name: "C".into(),
        course_shortname: "C".into(),
        due,
        url: String::new(),
        submission: Submission::default(),
        overdue: false,
    }
}

fn app() -> Moosle<FakeLms, FakeStore> {
    let site = SiteUrl::parse("portal.itas.ca").unwrap();
    Moosle::new(
        FakeLms {
            expired: Mutex::new(false),
        },
        FakeStore::default(),
        site,
    )
}

#[test]
fn first_launch_offers_the_default_site() {
    let info = block_on(app().restore()).unwrap();
    assert_eq!(info.site_url, "https://portal.itas.ca");
    assert!(info.user.is_none());
}

#[test]
fn login_remembers_the_token_only_when_asked() {
    let app = app();
    assert!(matches!(
        block_on(app.login("x.test", "s", "bad", true)),
        Err(Error::InvalidLogin(_))
    ));
    block_on(app.login("x.test", "s", "pw", false)).unwrap();
    assert!(app.store.load().unwrap().unwrap().token.is_none());
    block_on(app.login("x.test", "s", "pw", true)).unwrap();
    assert!(app.store.load().unwrap().unwrap().token.is_some());
    assert!(block_on(app.restore()).unwrap().user.is_some());
}

#[test]
fn dashboard_keeps_assignments_whose_status_failed_to_load() {
    let app = app();
    block_on(app.login("x.test", "s", "pw", true)).unwrap();
    let dashboard = block_on(app.dashboard()).unwrap();
    let statuses: Vec<_> = dashboard
        .assignments
        .iter()
        .map(|a| (a.id, a.overdue, a.submission.status))
        .collect();
    assert_eq!(
        statuses,
        vec![
            (2, true, SubmissionStatus::Unknown),
            (1, false, SubmissionStatus::Draft)
        ]
    );
}

#[test]
fn an_expired_session_signs_the_user_out() {
    let app = app();
    block_on(app.login("x.test", "s", "pw", true)).unwrap();
    *app.lms.expired.lock().unwrap() = true;
    assert!(block_on(app.dashboard()).is_err_and(|e| e.is_session_expired()));
    assert!(app.store.load().unwrap().unwrap().token.is_none());
    assert!(block_on(app.dashboard()).is_err_and(|e| e.is_session_expired()));
}

#[test]
fn logout_forgets_the_token_but_keeps_the_username() {
    let app = app();
    block_on(app.login("x.test", "s", "pw", true)).unwrap();
    app.logout().unwrap();
    let info = block_on(app.restore()).unwrap();
    assert!(info.user.is_none());
    assert_eq!(info.username, "s");
}
