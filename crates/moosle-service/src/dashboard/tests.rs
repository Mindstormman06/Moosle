use futures::executor::block_on;
use moosle_core::SubmissionStatus;

use crate::testing::accounts;
use crate::DashboardService;

#[test]
fn keeps_assignments_whose_status_failed_to_load() {
    let (accounts, lms, _) = accounts();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    let dashboard = block_on(DashboardService::new(lms, accounts).load()).unwrap();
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
fn an_expired_sign_in_is_forgotten() {
    let (accounts, lms, store) = accounts();
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    *lms.expired.lock().unwrap() = true;
    let dashboard = DashboardService::new(lms, accounts.clone());
    assert!(block_on(dashboard.load()).is_err_and(|e| e.is_session_expired()));
    assert!(!store.has_token("s"));
    assert!(!accounts.start().unwrap().signed_in);
}
