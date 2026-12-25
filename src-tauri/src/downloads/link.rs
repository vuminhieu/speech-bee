//! Finds out which video a link means.

use serde::{Deserialize, Serialize};
use tauri::Url;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Site {
    Youtube,
    X,
}

/// A link to a single video, or to a post that has some.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The same for every way to write a link to this video. Safe as a folder name.
    pub id: String,
    pub site: Site,
    /// Written anew from the ID, so that nothing else in what the user pasted reaches yt-dlp.
    pub url: String,
}

/// Everything in a pasted text that could be a link.
pub fn links_in(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace().filter(|word| word.contains('/'))
}

impl Link {
    pub fn parse(text: &str) -> Result<Self, String> {
        // Browsers leave out the beginning, and so do people.
        let full = if text.contains("://") { text.to_owned() } else { format!("https://{text}") };
        let unknown = || format!("Không hiểu link này: {text}");
        let url = Url::parse(&full).map_err(|_| unknown())?;
        let host = url.host_str().unwrap_or_default();
        let host = ["www.", "m.", "mobile.", "music."].iter().find_map(|prefix| host.strip_prefix(prefix)).unwrap_or(host);
        let parts: Vec<&str> = url.path().split('/').filter(|part| !part.is_empty()).collect();
        match host {
            "youtu.be" => youtube(parts.first().copied()),
            "youtube.com" | "youtube-nocookie.com" => match parts[..] {
                ["watch", ..] => youtube(url.query_pairs().find(|(name, _)| name == "v").as_ref().map(|(_, id)| id.as_ref())),
                ["shorts" | "live" | "embed" | "v", id, ..] => youtube(Some(id)),
                _ => Err("Đây là link kênh hoặc danh sách phát. Hãy mở một video rồi chép link của video đó.".into()),
            },
            "x.com" | "twitter.com" => x(&parts),
            _ if !matches!(url.scheme(), "http" | "https") || !host.contains('.') => Err(unknown()),
            _ => Err(format!("Hiện chỉ tải được từ YouTube và X, chưa tải được từ {host}.")),
        }
    }
}

fn youtube(id: Option<&str>) -> Result<Link, String> {
    let is_id = |id: &&str| id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    let id = id.filter(is_id).ok_or("Link YouTube này không trỏ tới video nào.")?;
    Ok(Link { id: format!("youtube-{id}"), site: Site::Youtube, url: format!("https://www.youtube.com/watch?v={id}") })
}

fn x(parts: &[&str]) -> Result<Link, String> {
    let is_number = |text: &&&str| !text.is_empty() && text.len() <= 20 && text.bytes().all(|b| b.is_ascii_digit());
    let status = parts.iter().position(|part| matches!(*part, "status" | "statuses"));
    let after = |n: usize| status.and_then(|at| parts.get(at + n));
    let post = after(1).filter(is_number).ok_or("Link X này không trỏ tới bài viết nào.")?;
    // A post can have several videos. Without a number all of them are meant.
    match after(2).filter(|part| **part == "video").and_then(|_| after(3)).filter(is_number) {
        Some(n) => Ok(Link { id: format!("x-{post}-{n}"), site: Site::X, url: format!("https://x.com/i/status/{post}/video/{n}") }),
        None => Ok(Link { id: format!("x-{post}"), site: Site::X, url: format!("https://x.com/i/status/{post}") }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_links_to_one_youtube_video_are_the_same() {
        for text in [
            "https://youtu.be/ysPbXH0LpIE",
            "https://youtu.be/ysPbXH0LpIE?si=abc&t=30",
            "youtu.be/ysPbXH0LpIE",
            "https://www.youtube.com/watch?v=ysPbXH0LpIE",
            "http://m.youtube.com/watch?app=desktop&v=ysPbXH0LpIE&list=PLf2m23nhTg1P5BsOHUOXyQz5RhfUSSVUi&index=2",
            "https://www.youtube.com/shorts/ysPbXH0LpIE",
            "https://www.youtube.com/live/ysPbXH0LpIE?feature=share",
        ] {
            let link = Link::parse(text).unwrap();
            assert_eq!((link.id.as_str(), link.url.as_str()), ("youtube-ysPbXH0LpIE", "https://www.youtube.com/watch?v=ysPbXH0LpIE"), "{text}");
        }
    }

    #[test]
    fn a_post_on_x_is_found_whoever_wrote_it() {
        for text in ["https://x.com/i/status/2135943263949607007", "https://twitter.com/someone/status/2135943263949607007?s=20", "x.com/i/web/status/2135943263949607007"] {
            assert_eq!(Link::parse(text).unwrap().url, "https://x.com/i/status/2135943263949607007", "{text}");
        }
        let second = Link::parse("https://x.com/someone/status/2135943263949607007/video/2").unwrap();
        assert_eq!((second.id.as_str(), second.url.as_str()), ("x-2135943263949607007-2", "https://x.com/i/status/2135943263949607007/video/2"));
    }

    #[test]
    fn anything_else_is_refused_with_a_reason() {
        for (text, reason) in [
            ("https://www.youtube.com/playlist?list=PLFgquLnL59alCl_2TQvOiD5Vgm1hCaGSI", "danh sách phát"),
            ("https://www.youtube.com/@anthropic-ai/videos", "kênh"),
            ("https://www.youtube.com/watch?v=short", "video nào"),
            ("https://www.youtube.com/watch?list=abc", "video nào"),
            ("https://x.com/someone", "bài viết nào"),
            ("https://x.com/i/status/12/../../--exec", "bài viết nào"),
            ("https://vimeo.com/1", "vimeo.com"),
            ("https://notyoutube.com/watch?v=ysPbXH0LpIE", "notyoutube.com"),
            ("file:///C:/Windows/win.ini", "Không hiểu"),
            ("--exec=calc/x", "Không hiểu"),
        ] {
            let error = Link::parse(text).unwrap_err();
            assert!(error.contains(reason), "{text}: {error}");
        }
    }

    #[test]
    fn links_are_found_between_other_words() {
        let text = "Xem cái này:\r\nhttps://youtu.be/ysPbXH0LpIE\n\n  https://x.com/i/status/20 nhé";
        assert_eq!(links_in(text).collect::<Vec<_>>(), ["https://youtu.be/ysPbXH0LpIE", "https://x.com/i/status/20"]);
    }
}
