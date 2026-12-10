use futures::executor::block_on;

use super::*;
use crate::testing::{services, Recorder};

fn signed_in_with_a_synced_dashboard() -> (
    LinkService<crate::testing::FakeLms>,
    crate::testing::Services,
) {
    let services = services();
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    block_on(sync.sync(&Recorder::default()));
    let links = LinkService::new(lms.clone(), accounts.clone(), cache.clone());
    (links, services)
}

#[test]
fn a_site_link_signs_in_once_then_opens_as_it_is_for_a_while() {
    let (links, _services) = signed_in_with_a_synced_dashboard();
    let url = "https://x.test/mod/quiz/view.php?id=5";
    assert_eq!(
        block_on(links.browser_link(url)).unwrap(),
        format!("{url}#signed-in")
    );
    assert_eq!(block_on(links.browser_link(url)).unwrap(), url);
}

#[test]
fn other_links_open_as_they_are() {
    let (links, _services) = signed_in_with_a_synced_dashboard();
    for url in [
        "https://x.test.evil.example/a",
        "https://elsewhere.example/x",
    ] {
        assert_eq!(block_on(links.browser_link(url)).unwrap(), url);
    }
    // No key was used up on those.
    let url = "https://x.test/course/view.php?id=1";
    assert_eq!(
        block_on(links.browser_link(url)).unwrap(),
        format!("{url}#signed-in")
    );
}

#[test]
fn a_site_without_keys_opens_links_as_they_are() {
    let services = services();
    let (accounts, sync, cache, lms, _) = &services;
    block_on(accounts.login("x.test", "s", "pw", true)).unwrap();
    lms.features.lock().unwrap().autologin = false;
    block_on(sync.sync(&Recorder::default()));
    let links = LinkService::new(lms.clone(), accounts.clone(), cache.clone());
    let url = "https://x.test/course/view.php?id=1";
    assert_eq!(block_on(links.browser_link(url)).unwrap(), url);
}

#[test]
fn the_calendar_link_is_asked_for_only_where_the_site_offers_it() {
    let (links, services) = signed_in_with_a_synced_dashboard();
    assert_eq!(
        block_on(links.calendar_feed()).unwrap(),
        "https://x.test/calendar/export_execute.php?userid=2&authtoken=t"
    );
    let (accounts, sync, _, lms, _) = &services;
    lms.features.lock().unwrap().calendar_export = false;
    block_on(sync.sync(&Recorder::default()));
    assert!(block_on(links.calendar_feed()).is_err());
    accounts.logout().unwrap();
    assert!(block_on(links.calendar_feed()).is_err());
}
