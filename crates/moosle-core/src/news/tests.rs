use super::*;

fn grade(name: &str, graded: i64) -> RecentGrade {
    RecentGrade {
        course_id: 1,
        name: name.into(),
        module: None,
        grade: "1 / 1".into(),
        percent: None,
        graded,
        url: None,
    }
}

#[test]
fn keeps_the_newest_first() {
    let grades = (0..12).map(|i| grade(&format!("g{i}"), i)).collect();
    let news = News::newest(grades, Vec::new(), 99);
    assert_eq!(news.grades.len(), KEPT);
    assert_eq!(news.grades[0].name, "g11");
    assert_eq!(news.grades[KEPT - 1].name, "g4");
}

#[test]
fn shows_grades_as_the_site_does() {
    assert_eq!(grade_text(18.0, 0.0, 20.0), ("18 / 20".into(), Some(90.0)));
    assert_eq!(grade_text(7.5, 0.0, 10.0).0, "7.5 / 10");
    assert_eq!(grade_text(2.333_33, 0.0, 3.0).0, "2.33 / 3");
    assert_eq!(grade_text(3.0, 1.0, 5.0).1, Some(50.0));
    assert_eq!(grade_text(0.0, 0.0, 0.0).1, None);
}
