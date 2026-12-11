use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use moosle_core::{
    AccountId, AccountStore, Accounts, ActivityCompletion, AlertState, Assignment, BrowserLogin,
    Cache, Course, CourseContents, Credentials, Dashboard, Deadline, DoneStore, Error, Features,
    FeedItem, Lms, LoginMethod, Marking, News, Result, SiteCheck, SiteUrl, Submission,
    SubmissionStatus, SyncEvents, SyncStatus, Token, User,
};

use crate::clock::unix_now;
use crate::{AccountData, AccountService, SyncService};

mod contents;
mod files;
mod news;
mod notes;
mod submit;

pub(crate) use crate::testing::files::FakeFiles;
pub(crate) use crate::testing::news::FakeNews;
pub(crate) use crate::testing::submit::FakeAssignment;

/// An in-memory cache.
#[derive(Default)]
pub(crate) struct FakeCache(
    Mutex<HashMap<AccountId, Dashboard>>,
    Mutex<HashMap<AccountId, AlertState>>,
    Mutex<HashMap<(AccountId, i64), CourseContents>>,
    Mutex<HashMap<AccountId, News>>,
);

impl Cache for FakeCache {
    fn dashboard(&self, account: &AccountId) -> Result<Option<Dashboard>> {
        Ok(self.0.lock().unwrap().get(account).cloned())
    }

    fn save_dashboard(&self, account: &AccountId, dashboard: &Dashboard) -> Result<()> {
        self.0
            .lock()
            .unwrap()
            .insert(account.clone(), dashboard.clone());
        Ok(())
    }

    fn alert_state(&self, account: &AccountId) -> Result<Option<AlertState>> {
        Ok(self.1.lock().unwrap().get(account).cloned())
    }

    fn save_alert_state(&self, account: &AccountId, state: &AlertState) -> Result<()> {
        self.1
            .lock()
            .unwrap()
            .insert(account.clone(), state.clone());
        Ok(())
    }

    fn course_contents(
        &self,
        account: &AccountId,
        course_id: i64,
    ) -> Result<Option<CourseContents>> {
        let all = self.2.lock().unwrap();
        Ok(all.get(&(account.clone(), course_id)).cloned())
    }

    fn save_course_contents(&self, account: &AccountId, contents: &CourseContents) -> Result<()> {
        let key = (account.clone(), contents.course_id);
        self.2.lock().unwrap().insert(key, contents.clone());
        Ok(())
    }

    fn news(&self, account: &AccountId) -> Result<Option<News>> {
        Ok(self.3.lock().unwrap().get(account).cloned())
    }

    fn save_news(&self, account: &AccountId, news: &News) -> Result<()> {
        self.3.lock().unwrap().insert(account.clone(), news.clone());
        Ok(())
    }

    fn forget(&self, account: &AccountId) -> Result<()> {
        self.0.lock().unwrap().remove(account);
        self.1.lock().unwrap().remove(account);
        self.2.lock().unwrap().retain(|(a, _), _| a != account);
        self.3.lock().unwrap().remove(account);
        Ok(())
    }
}

/// An in-memory LMS with one user, one course, two assignments and a quiz.
///
/// The password "pw" signs in; the status lookup for assignment 2 always fails.
/// `while_fetching` runs once, part-way through loading the courses, to stand
/// for something the user does while a sync is under way. The site offers
/// every feature until a test changes `features`, and is down for
/// maintenance while `down` is set. Activities have no completion tracking
/// unless a test puts them in `completion`. Personal tasks live in `tasks`,
/// numbered from 1. Due dates count from when the fake was made, so they stay
/// put between syncs. `shift` moves assignment 1's due date by that many
/// seconds. `feed` and `inbox` are the notifications and unread messages.
/// `assignment` is the one assignment that takes submissions, and `news`
/// the grades and announcements in the course.
pub(crate) struct FakeLms {
    pub expired: Mutex<bool>,
    pub while_fetching: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    pub features: Mutex<Features>,
    pub images: Mutex<u32>,
    pub down: Mutex<bool>,
    pub completion: Mutex<HashMap<i64, ActivityCompletion>>,
    pub tasks: Mutex<Vec<Deadline>>,
    pub shift: Mutex<i64>,
    pub feed: Mutex<Vec<FeedItem>>,
    pub inbox: Mutex<Vec<FeedItem>>,
    pub assignment: Mutex<FakeAssignment>,
    pub news: Mutex<FakeNews>,
    pub now: i64,
}

impl Default for FakeLms {
    fn default() -> Self {
        Self {
            expired: Mutex::new(false),
            while_fetching: Mutex::new(None),
            features: Mutex::new(Features::all()),
            images: Mutex::new(0),
            down: Mutex::new(false),
            completion: Mutex::new(HashMap::new()),
            tasks: Mutex::new(Vec::new()),
            shift: Mutex::new(0),
            feed: Mutex::new(Vec::new()),
            inbox: Mutex::new(Vec::new()),
            assignment: Mutex::new(FakeAssignment::default()),
            news: Mutex::new(FakeNews::default()),
            now: unix_now(),
        }
    }
}

/// An in-memory account store whose clones share the same data.
#[derive(Clone, Default)]
pub(crate) struct FakeStore {
    accounts: Arc<Mutex<Accounts>>,
    tokens: Arc<Mutex<HashMap<AccountId, Token>>>,
    done: Arc<Mutex<HashMap<AccountId, BTreeSet<String>>>>,
    notes: Arc<Mutex<HashMap<(AccountId, i64), String>>>,
}

impl DoneStore for FakeStore {
    fn done(&self, account: &AccountId) -> Result<BTreeSet<String>> {
        Ok(self
            .done
            .lock()
            .unwrap()
            .get(account)
            .cloned()
            .unwrap_or_default())
    }

    fn set_done(&self, account: &AccountId, key: &str, done: bool) -> Result<()> {
        let mut all = self.done.lock().unwrap();
        let keys = all.entry(account.clone()).or_default();
        if done {
            keys.insert(key.to_string());
        } else {
            keys.remove(key);
        }
        Ok(())
    }

    fn forget(&self, account: &AccountId) -> Result<()> {
        self.done.lock().unwrap().remove(account);
        Ok(())
    }
}

impl FakeStore {
    pub fn has_token(&self, username: &str) -> bool {
        self.tokens
            .lock()
            .unwrap()
            .keys()
            .any(|id| id.as_str().starts_with(&format!("{username}@")))
    }
}

impl FakeLms {
    // The quiz the timeline lists, due two hours after `now`.
    pub fn timeline_quiz(&self) -> Deadline {
        Deadline {
            key: Deadline::event_key(50),
            name: "Quiz".into(),
            kind: "Quiz".into(),
            module: "quiz".into(),
            cmid: Some(50),
            course_id: Some(1),
            course_name: "C".into(),
            due: self.now + 7200,
            url: String::new(),
            action: Some("Attempt quiz now".into()),
            submission: None,
            marking: Marking::Local,
            moved: None,
            done: false,
            overdue: false,
        }
    }

    pub fn check(&self, credentials: &Credentials) -> Result<()> {
        if *self.expired.lock().unwrap() || credentials.token.expose() != "good" {
            return Err(Error::session_expired());
        }
        Ok(())
    }
}

impl Lms for FakeLms {
    async fn check_site(&self, site: &SiteUrl) -> Result<SiteCheck> {
        if *self.down.lock().unwrap() {
            return Err(Error::Unavailable("Site is down for maintenance.".into()));
        }
        Ok(SiteCheck {
            site_url: site.to_string(),
            name: "Site".into(),
            login: LoginMethod::Password,
            providers: Vec::new(),
            forgotten_password_url: None,
            logo_url: Some(site.endpoint("logo.png")),
            logo: None,
        })
    }

    async fn browser_login(&self, site: &SiteUrl, _provider: Option<&str>) -> Result<BrowserLogin> {
        Ok(BrowserLogin {
            site: site.clone(),
            url: site.endpoint("launch.php"),
            passport: "p".into(),
        })
    }

    async fn image(&self, url: &str) -> Result<String> {
        *self.images.lock().unwrap() += 1;
        Ok(format!("data:image/png;base64,{url}"))
    }

    // Only the link carrying the passport signs in.
    fn browser_login_token(&self, login: &BrowserLogin, link: &str) -> Result<Token> {
        match link.strip_prefix("moosle://token=") {
            Some(passport) if passport == login.passport => Ok(Token::new("good")),
            _ => Err(Error::InvalidLogin("not this sign-in".into())),
        }
    }

    async fn login(&self, _site: &SiteUrl, _username: &str, password: &str) -> Result<Token> {
        match password {
            "pw" => Ok(Token::new("good").with_private(Some("private".into()))),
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
            features: *self.features.lock().unwrap(),
        })
    }

    async fn courses(&self, credentials: &Credentials) -> Result<Vec<Course>> {
        self.check(credentials)?;
        let action = self.while_fetching.lock().unwrap().take();
        if let Some(action) = action {
            action();
        }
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
        let now = self.now;
        let shift = *self.shift.lock().unwrap();
        Ok(vec![
            assignment(1, now + 3600 + shift),
            assignment(2, now - 3600),
        ])
    }

    // A quiz, and assignment 1 again, as a timeline lists an unsubmitted
    // assignment: under the event's own id, on the assignment's page.
    async fn timeline(&self, credentials: &Credentials, _from: i64) -> Result<Vec<Deadline>> {
        self.check(credentials)?;
        let quiz = self.timeline_quiz();
        let again = Deadline {
            key: Deadline::event_key(51),
            name: "a1 is due".into(),
            kind: "Assignment is due".into(),
            module: "assign".into(),
            cmid: Some(1),
            submission: None,
            ..quiz.clone()
        };
        Ok(vec![quiz, again])
    }
    async fn personal_tasks(&self, credentials: &Credentials, _from: i64) -> Result<Vec<Deadline>> {
        self.check(credentials)?;
        Ok(self.tasks.lock().unwrap().clone())
    }

    async fn add_personal_task(
        &self,
        credentials: &Credentials,
        name: &str,
        due: i64,
    ) -> Result<Deadline> {
        self.check(credentials)?;
        let mut tasks = self.tasks.lock().unwrap();
        let id = i64::try_from(tasks.len()).unwrap() + 1;
        let task = Deadline {
            key: Deadline::task_key(id),
            name: name.to_string(),
            kind: "Task".into(),
            module: "user".into(),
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
        };
        tasks.push(task.clone());
        Ok(task)
    }

    async fn remove_personal_task(&self, credentials: &Credentials, id: i64) -> Result<()> {
        self.check(credentials)?;
        self.tasks
            .lock()
            .unwrap()
            .retain(|t| t.key != Deadline::task_key(id));
        Ok(())
    }

    async fn notifications(
        &self,
        credentials: &Credentials,
        _user_id: i64,
    ) -> Result<Vec<FeedItem>> {
        self.check(credentials)?;
        Ok(self.feed.lock().unwrap().clone())
    }

    async fn messages(&self, credentials: &Credentials, _user_id: i64) -> Result<Vec<FeedItem>> {
        self.check(credentials)?;
        Ok(self.inbox.lock().unwrap().clone())
    }

    async fn calendar_feed(&self, credentials: &Credentials, user_id: i64) -> Result<String> {
        self.check(credentials)?;
        Ok(format!(
            "{}/calendar/export_execute.php?userid={user_id}&authtoken=t",
            credentials.site
        ))
    }

    async fn autologin(&self, credentials: &Credentials, url: &str) -> Result<String> {
        self.check(credentials)?;
        Ok(format!("{url}#signed-in"))
    }

    async fn completion(
        &self,
        credentials: &Credentials,
        _course_id: i64,
        _user_id: i64,
    ) -> Result<Vec<ActivityCompletion>> {
        self.check(credentials)?;
        Ok(self.completion.lock().unwrap().values().copied().collect())
    }

    async fn set_completion(
        &self,
        credentials: &Credentials,
        cmid: i64,
        complete: bool,
    ) -> Result<()> {
        self.check(credentials)?;
        match self.completion.lock().unwrap().get_mut(&cmid) {
            Some(c) if c.manual => {
                c.complete = complete;
                Ok(())
            }
            _ => Err(Error::Remote("Not manual".into())),
        }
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

impl AccountStore for FakeStore {
    fn load(&self) -> Result<Accounts> {
        Ok(self.accounts.lock().unwrap().clone())
    }

    fn save(&self, accounts: &Accounts) -> Result<()> {
        *self.accounts.lock().unwrap() = accounts.clone();
        Ok(())
    }

    fn token(&self, account: &AccountId) -> Result<Option<Token>> {
        Ok(self.tokens.lock().unwrap().get(account).cloned())
    }

    fn set_token(&self, account: &AccountId, token: Option<&Token>) -> Result<()> {
        let mut tokens = self.tokens.lock().unwrap();
        match token {
            Some(token) => tokens.insert(account.clone(), token.clone()),
            None => tokens.remove(account),
        };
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
    }
}

/// The services as the app wires them, over in-memory fakes.
pub(crate) type Services = (
    Arc<AccountService<FakeLms>>,
    SyncService<FakeLms>,
    Arc<FakeCache>,
    Arc<FakeLms>,
    FakeStore,
);

// The data each account keeps, over the given fakes.
pub(crate) fn data(cache: Arc<FakeCache>, store: &FakeStore, files: Arc<FakeFiles>) -> AccountData {
    AccountData {
        cache,
        done: Arc::new(store.clone()),
        files,
        notes: Arc::new(store.clone()),
    }
}

pub(crate) fn services() -> Services {
    services_with(Arc::new(FakeFiles::default()))
}

pub(crate) fn services_with(files: Arc<FakeFiles>) -> Services {
    let lms = Arc::new(FakeLms::default());
    let store = FakeStore::default();
    let cache = Arc::new(FakeCache::default());
    let site = SiteUrl::parse("portal.itas.ca").unwrap();
    let data = data(cache.clone(), &store, files);
    let accounts = Arc::new(AccountService::new(
        lms.clone(),
        Box::new(store.clone()),
        data.clone(),
        site,
    ));
    let sync = SyncService::new(lms.clone(), accounts.clone(), cache.clone(), data.done);
    (accounts, sync, cache, lms, store)
}

pub(crate) fn accounts() -> (Arc<AccountService<FakeLms>>, Arc<FakeLms>, FakeStore) {
    let (accounts, _, _, lms, store) = services();
    (accounts, lms, store)
}

/// Records every report the sync engine makes, in order.
#[derive(Default)]
pub(crate) struct Recorder(pub Mutex<Vec<String>>);

impl SyncEvents for Recorder {
    fn status(&self, status: &SyncStatus) {
        let state = match (&status.error, status.syncing) {
            (_, true) => "syncing".to_string(),
            (None, false) => "idle".to_string(),
            (Some(e), false) => format!("failed: {e}"),
        };
        self.0.lock().unwrap().push(state);
    }

    fn dashboard(&self, _account: &AccountId, dashboard: &Dashboard) {
        let line = format!("dashboard with {}", dashboard.deadlines.len());
        self.0.lock().unwrap().push(line);
    }

    fn moved(&self, _account: &AccountId, deadlines: &[Deadline]) {
        let keys: Vec<&str> = deadlines.iter().map(|d| d.key.as_str()).collect();
        self.0
            .lock()
            .unwrap()
            .push(format!("moved {}", keys.join(" ")));
    }
}
