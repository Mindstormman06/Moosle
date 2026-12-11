use super::*;

fn site() -> SiteUrl {
    SiteUrl::parse("https://s").unwrap()
}

#[test]
fn reads_given_grades_and_leaves_out_the_rest() {
    let report: GradeReport = serde_json::from_value(serde_json::json!({
        "usergrades": [{"gradeitems": [
            {"itemname": "Lab 1", "itemtype": "mod", "itemmodule": "assign", "cmid": 5,
             "graderaw": 18.0, "gradedategraded": 100, "gradeformatted": "18.00", "grademin": 0, "grademax": 20},
            {"itemname": "Essay", "itemtype": "mod", "itemmodule": "assign", "cmid": 6, "scaleid": 2,
             "graderaw": 2.0, "gradedategraded": 200, "gradeformatted": "Pass", "grademin": 1, "grademax": 2},
            {"itemname": "Quiz 1", "itemtype": "mod", "itemmodule": "quiz", "cmid": 7,
             "graderaw": null, "gradedategraded": null, "gradeformatted": "-"},
            {"itemname": "Secret", "itemtype": "mod", "graderaw": 1.0, "gradedategraded": 300, "gradeishidden": true},
            {"itemname": null, "itemtype": "course", "graderaw": 50.0, "gradedategraded": 400, "grademax": 100}
        ]}]
    }))
    .unwrap();
    let grades: Vec<_> = report
        .usergrades
        .into_iter()
        .flat_map(|u| u.gradeitems)
        .filter_map(|i| i.into_grade(9, &site()))
        .collect();
    assert_eq!(grades.len(), 2);
    assert_eq!(grades[0].grade, "18 / 20");
    assert_eq!(grades[0].percent, Some(90.0));
    assert_eq!(
        grades[0].url.as_deref(),
        Some("https://s/mod/assign/view.php?id=5")
    );
    assert_eq!(
        (grades[1].grade.as_str(), grades[1].percent),
        ("Pass", None)
    );
}

#[test]
fn reads_announcements_as_plain_text() {
    let list: DiscussionList = serde_json::from_value(serde_json::json!({
        "discussions": [{"discussion": 41, "subject": "Lab &amp; exam", "message": format!("<p>{}</p>", "word ".repeat(60)),
            "userfullname": "Pat Teacher", "created": 77, "pinned": true}]
    }))
    .unwrap();
    let post = list
        .discussions
        .into_iter()
        .next()
        .unwrap()
        .into_announcement(3, &site());
    assert_eq!(post.subject, "Lab & exam");
    assert!(post.excerpt.ends_with('…') && post.excerpt.chars().count() <= EXCERPT + 1);
    assert_eq!(post.url, "https://s/mod/forum/discuss.php?d=41");
    assert!(post.pinned);
}
