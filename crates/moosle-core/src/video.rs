// The YouTube video a link plays, if it is one: its 11-character id, from
// any of the forms YouTube shares links in.
pub fn youtube_id(link: &str) -> Option<String> {
    let url = url::Url::parse(link).ok()?;
    let host = url
        .host_str()?
        .trim_start_matches("www.")
        .trim_start_matches("m.");
    let mut segments = url.path_segments()?.filter(|s| !s.is_empty());
    let id = match host {
        "youtu.be" => segments.next()?.to_string(),
        "youtube.com" | "youtube-nocookie.com" | "music.youtube.com" => match segments.next()? {
            "watch" => url.query_pairs().find(|(k, _)| k == "v")?.1.into_owned(),
            "embed" | "shorts" | "live" | "v" => segments.next()?.to_string(),
            _ => return None,
        },
        _ => return None,
    };
    let valid = id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    valid.then_some(id)
}

// The YouTube page that plays the video `id`, if `id` is a video id.
pub fn youtube_watch_url(id: &str) -> Option<String> {
    let link = format!("https://www.youtube.com/watch?v={id}");
    (youtube_id(&link).as_deref() == Some(id)).then_some(link)
}

// Whether a window playing a video may go to `link`: YouTube itself, and
// Google's pages for signing in and for cookie consent. Anything else opens in
// the browser instead.
pub fn video_window_allows(link: &str) -> bool {
    let Ok(url) = url::Url::parse(link) else {
        return false;
    };
    if url.scheme() == "about" {
        return url.path() == "blank";
    }
    let within = |host: &str, domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    url.scheme() == "https"
        && url.host_str().is_some_and(|host| {
            ["youtube.com", "youtube-nocookie.com", "google.com"]
                .iter()
                .any(|domain| within(host, domain))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_only_real_video_ids() {
        assert_eq!(
            youtube_watch_url("dQw4w9WgXcQ").as_deref(),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ")
        );
        for id in ["", "short", "dQw4w9WgXcQ&list=x", "../../evil1"] {
            assert_eq!(youtube_watch_url(id), None, "{id}");
        }
    }

    #[test]
    fn a_video_window_stays_on_youtube() {
        for link in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://consent.youtube.com/m?continue=x",
            "https://accounts.google.com/ServiceLogin",
            "about:blank",
        ] {
            assert!(video_window_allows(link), "{link}");
        }
        for link in [
            "http://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://example.com/",
            "https://youtube.com.example.com/",
            "https://notyoutube.com/",
            "file:///C:/Windows",
            "about:srcdoc",
        ] {
            assert!(!video_window_allows(link), "{link}");
        }
    }

    #[test]
    fn finds_the_video_in_every_form_of_link() {
        for link in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42s",
            "https://youtu.be/dQw4w9WgXcQ?si=abc",
            "https://m.youtube.com/watch?feature=share&v=dQw4w9WgXcQ",
            "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ",
            "https://youtube.com/shorts/dQw4w9WgXcQ",
            "http://www.youtube.com/live/dQw4w9WgXcQ",
        ] {
            assert_eq!(youtube_id(link).as_deref(), Some("dQw4w9WgXcQ"), "{link}");
        }
    }

    #[test]
    fn other_links_are_not_videos() {
        for link in [
            "https://www.youtube.com/@channel",
            "https://www.youtube.com/watch?v=short",
            "https://youtu.be/dQw4w9WgXc/../x",
            "https://example.com/watch?v=dQw4w9WgXcQ",
            "https://notyoutube.com/watch?v=dQw4w9WgXcQ",
            "not a link",
        ] {
            assert_eq!(youtube_id(link), None, "{link}");
        }
    }
}
