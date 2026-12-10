use std::sync::Arc;

use futures::executor::block_on;
use moosle_core::{Error, SiteUrl};

use crate::testing::{accounts, data, FakeCache, FakeFiles};
use crate::AccountService;

#[test]
fn first_launch_offers_the_default_site() {
    let (service, _, _) = accounts();
    let info = service.start().unwrap();
    assert_eq!(info.site_url, "https://portal.itas.ca");
    assert!(info.accounts.is_empty());
    assert!(!info.signed_in);
}

#[test]
fn login_remembers_the_token_only_when_asked() {
    let (service, _, store) = accounts();
    assert!(matches!(
        block_on(service.login("x.test", "s", "bad", true)),
        Err(Error::InvalidLogin(_))
    ));
    let info = block_on(service.login("x.test", " s ", "pw", false)).unwrap();
    assert!(info.signed_in);
    assert_eq!(info.accounts[0].fullname, "Student");
    assert!(!store.has_token("s"));

    block_on(service.login("x.test", "s", "pw", true)).unwrap();
    assert!(store.has_token("s"));
    assert_eq!(service.start().unwrap().accounts.len(), 1);
}

#[test]
fn a_remembered_account_starts_signed_in_without_the_network() {
    let (service, lms, store) = accounts();
    block_on(service.login("x.test", "s", "pw", true)).unwrap();
    // Every LMS call now fails, so starting must not make one.
    *lms.expired.lock().unwrap() = true;
    let site = SiteUrl::parse("portal.itas.ca").unwrap();
    let data = data(
        Arc::new(FakeCache::default()),
        &store,
        Arc::new(FakeFiles::default()),
    );
    let restarted = AccountService::new(lms, Box::new(store), data, site);
    assert!(restarted.start().unwrap().signed_in);
}

#[test]
fn switching_keeps_each_account_and_its_sign_in() {
    let (service, _, _) = accounts();
    block_on(service.login("a.test", "s", "pw", true)).unwrap();
    let only_now = block_on(service.login("b.test", "s", "pw", false)).unwrap();
    assert_eq!(only_now.accounts.len(), 2);

    let a = only_now.accounts[0].id.clone();
    let on_a = service.switch(&a).unwrap();
    assert!(on_a.signed_in);
    assert_eq!(on_a.site_url, "https://a.test");

    // The account that was not remembered needs its password again.
    let b = only_now.accounts[1].id.clone();
    let on_b = service.switch(&b).unwrap();
    assert!(!on_b.signed_in);
    assert_eq!(on_b.site_url, "https://b.test");
}

#[test]
fn logout_forgets_the_token_but_keeps_the_account() {
    let (service, _, store) = accounts();
    block_on(service.login("x.test", "s", "pw", true)).unwrap();
    let info = service.logout().unwrap();
    assert!(!info.signed_in);
    assert_eq!(info.username, "s");
    assert!(!info.accounts[0].remembered);
    assert!(!store.has_token("s"));
    assert!(service.credentials().is_err_and(|e| e.is_session_expired()));
}

#[test]
fn removing_an_account_moves_to_the_next() {
    let (service, _, store) = accounts();
    block_on(service.login("a.test", "s", "pw", true)).unwrap();
    let both = block_on(service.login("b.test", "t", "pw", true)).unwrap();
    let info = service.remove(&both.accounts[1].id).unwrap();
    assert_eq!(info.accounts.len(), 1);
    assert_eq!(info.active, Some(both.accounts[0].id.clone()));
    assert!(info.signed_in);
    assert!(!store.has_token("t"));
}

#[test]
fn checking_a_site_reads_what_the_user_typed() {
    let (service, _, _) = accounts();
    let site = block_on(service.check_site(" school.edu/moodle/ ")).unwrap();
    assert_eq!(site.site_url, "https://school.edu/moodle");
    assert!(site.logo.is_some_and(|l| l.starts_with("data:image/png")));
    assert!(block_on(service.check_site("   ")).is_err());
}

#[test]
fn a_browser_sign_in_finishes_with_the_link_the_site_sends() {
    let (service, _, store) = accounts();
    let page = block_on(service.start_browser_login("x.test", Some("3"), true)).unwrap();
    assert_eq!(page, "https://x.test/launch.php");
    let wrong = block_on(service.finish_browser_login("moosle://token=other"));
    assert!(matches!(wrong, Err(Error::InvalidLogin(_))));
    let info = block_on(service.finish_browser_login("moosle://token=p")).unwrap();
    assert!(info.signed_in);
    assert_eq!(info.username, "s");
    assert!(store.has_token("s"));
    let again = block_on(service.finish_browser_login("moosle://token=p"));
    assert!(matches!(again, Err(Error::InvalidLogin(_))));
}

#[test]
fn a_cancelled_browser_sign_in_ignores_its_link() {
    let (service, _, _) = accounts();
    block_on(service.start_browser_login("x.test", None, false)).unwrap();
    service.cancel_browser_login();
    assert!(block_on(service.finish_browser_login("moosle://token=p")).is_err());
}
