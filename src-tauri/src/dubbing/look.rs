//! How subtitles look when they are drawn into the picture, and what is hidden below them.

use serde::{Deserialize, Serialize};

/// Heights are given in this many parts of the picture, as ffmpeg does for SRT files.
const PARTS: f64 = 288.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Colour {
    #[default]
    White,
    Yellow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Behind {
    /// Black edges around the letters.
    #[default]
    Edges,
    /// A dark box, which also hides much of what is below it.
    Box,
}

/// An area of the picture, for subtitles that are part of it already. In shares of its width and height.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cover {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// Black instead of blurred.
    pub solid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    /// Height of the letters and distance from the lower edge, in 288 parts of the height of the picture.
    pub size: u16,
    pub bottom: u16,
    pub colour: Colour,
    pub behind: Behind,
    pub cover: Option<Cover>,
}

impl Default for Look {
    /// What ffmpeg does when nothing is said, and what every video had before there was a choice.
    fn default() -> Self {
        Self { size: 16, bottom: 10, colour: Colour::White, behind: Behind::Edges, cover: None }
    }
}

impl Look {
    /// Filters for the picture. `subtitles` is the bare name of an SRT file.
    pub fn filters(&self, subtitles: &str) -> Vec<String> {
        self.cover.map(|cover| cover.filter()).into_iter().chain([self.subtitles(subtitles)]).collect()
    }

    fn subtitles(&self, file: &str) -> String {
        let usual = Self::default();
        if (Self { cover: None, ..*self }) == usual {
            return format!("subtitles={file}");
        }
        let colour = match self.colour {
            Colour::White => "&H00FFFFFF",
            Colour::Yellow => "&H0033E6FF",
        };
        let behind = match self.behind {
            Behind::Edges => "BorderStyle=1,Outline=1,Shadow=0",
            // One box for all rows. Its margin is the depth of the shadow.
            Behind::Box => "BorderStyle=4,BackColour=&H38000000,Outline=0,Shadow=5",
        };
        let (size, bottom) = (self.size.clamp(8, 60), self.bottom.min((PARTS * 0.85) as u16));
        format!("subtitles={file}:force_style='FontSize={size},PrimaryColour={colour},{behind},MarginV={bottom}'")
    }
}

impl Cover {
    fn filter(self) -> String {
        const SMALLEST: f64 = 0.02;
        let (width, height) = (self.width.clamp(SMALLEST, 1.0), self.height.clamp(SMALLEST, 1.0));
        let (x, y) = (self.x.clamp(0.0, 1.0 - width), self.y.clamp(0.0, 1.0 - height));
        // Even numbers, because colours are stored for two pixels at once.
        let even = |side: &str, share: f64| format!("trunc({side}*{share:.4}/2)*2");
        if self.solid {
            return format!("drawbox=x={}:y={}:w={}:h={}:color=black:t=fill", even("iw", x), even("ih", y), even("iw", width), even("ih", height));
        }
        // As strong as the area is high, but no more than the filter allows.
        let radius = "max(0,min(h/5,min(cw,ch)/2-1))";
        format!(
            "split[whole][area];[area]crop=w='{}':h='{}':x='{}':y='{}',boxblur=lr='{radius}':lp=3[blurred];[whole][blurred]overlay=x='{}':y='{}'",
            even("iw", width), even("ih", height), even("iw", x), even("ih", y), even("W", x), even("H", y),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usual_look_is_what_videos_had_before() {
        assert_eq!(Look::default().filters("s.srt"), ["subtitles=s.srt"]);
        let covered = Look { cover: Some(Cover { x: 0.1, y: 0.8, width: 0.8, height: 0.1, solid: true }), ..Look::default() };
        assert_eq!(covered.filters("s.srt").len(), 2);
        assert_eq!(covered.filters("s.srt")[1], "subtitles=s.srt");
    }

    #[test]
    fn nothing_from_the_screen_leaves_the_picture() {
        let cover = Cover { x: 0.9, y: -1.0, width: 5.0, height: 0.0, solid: true };
        assert_eq!(cover.filter(), "drawbox=x=trunc(iw*0.0000/2)*2:y=trunc(ih*0.0000/2)*2:w=trunc(iw*1.0000/2)*2:h=trunc(ih*0.0200/2)*2:color=black:t=fill");
        let look = Look { size: 900, bottom: 900, ..Look::default() };
        assert!(look.subtitles("s.srt").contains("FontSize=60,") && look.subtitles("s.srt").contains("MarginV=244"));
    }
}
