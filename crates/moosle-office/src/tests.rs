use super::*;

#[test]
fn the_pdf_is_named_after_the_source() {
    let pdf = pdf_path(Path::new("/files/Week 2.slides.pptx"), Path::new("/out")).unwrap();
    assert_eq!(pdf, Path::new("/out").join("Week 2.slides.pdf"));
}

// Needs LibreOffice installed: `cargo test -p moosle-office -- --ignored`.
#[tokio::test]
#[ignore = "needs LibreOffice installed"]
async fn converts_a_text_file_to_pdf() {
    let dir = std::env::temp_dir().join(format!("moosle-office-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("notes.txt");
    std::fs::write(&source, "Hello from Moosle").unwrap();
    let office = LibreOffice::new(&dir);
    assert!(office.available());
    let pdf = office.to_pdf(&source, &dir.join("pdf")).await.unwrap();
    let bytes = std::fs::read(&pdf).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(bytes.starts_with(b"%PDF"));
}
