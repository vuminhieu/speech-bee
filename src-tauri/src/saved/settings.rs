//! Choices from the settings screen.

use super::Store;
use crate::dubbing::{
    look::Look,
    project::{Adds, AskedWords, Kind, Language, OriginalVoice},
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    Light,
    Dark,
    /// Whatever Windows uses.
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextSize {
    Small,
    Normal,
    Large,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Motion {
    /// Like the animation effects of Windows, which are off over Remote Desktop.
    System,
    Full,
    Reduced,
}

/// Options carried over from the last new dubbing. Source language and words source are stored separately in `DubbingStart`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DubbingChoices {
    pub kind: Kind,
    pub original_voice: OriginalVoice,
    pub adds: Adds,
    pub burn_subtitles: bool,
    #[serde(default)]
    pub look: Look,
}

/// Source language and words source of the last dubbing that actually started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DubbingStart {
    pub language: Language,
    pub words: AskedWords,
}

/// `None` is what was never chosen.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: Option<Theme>,
    pub auto_update_check: Option<bool>,
    /// Id of the voice new dubbings start with.
    pub dubbing_voice: Option<String>,
    pub text_size: Option<TextSize>,
    pub motion: Option<Motion>,
    pub dubbing_choices: Option<DubbingChoices>,
    pub dubbing_start: Option<DubbingStart>,
}

impl Store {
    /// What cannot be read counts as never chosen.
    pub fn settings(&self) -> Settings {
        Settings {
            theme: self.setting("theme"),
            auto_update_check: self.setting("autoUpdateCheck"),
            dubbing_voice: self.setting("dubbingVoice"),
            text_size: self.setting("textSize"),
            motion: self.setting("motion"),
            dubbing_choices: self.setting("dubbingChoices"),
            dubbing_start: self.setting("dubbingStart"),
        }
    }

    /// Leaves alone what is `None`.
    pub fn save_settings(&self, new: Settings) -> Result<(), String> {
        let json = |value: Result<String, serde_json::Error>| value.map_err(|e| e.to_string());
        let mut values = Vec::new();
        if let Some(theme) = new.theme {
            values.push(("theme", json(serde_json::to_string(&theme))?));
        }
        if let Some(on) = new.auto_update_check {
            values.push(("autoUpdateCheck", json(serde_json::to_string(&on))?));
        }
        if let Some(voice) = new.dubbing_voice {
            values.push(("dubbingVoice", json(serde_json::to_string(&voice))?));
        }
        if let Some(size) = new.text_size {
            values.push(("textSize", json(serde_json::to_string(&size))?));
        }
        if let Some(motion) = new.motion {
            values.push(("motion", json(serde_json::to_string(&motion))?));
        }
        if let Some(choices) = new.dubbing_choices {
            values.push(("dubbingChoices", json(serde_json::to_string(&choices))?));
        }
        if let Some(start) = new.dubbing_start {
            values.push(("dubbingStart", json(serde_json::to_string(&start))?));
        }
        self.with(|db| {
            let change = db.transaction()?;
            for (key, value) in &values {
                change.execute("INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = ?2", [*key, value])?;
            }
            Ok(change.commit()?)
        })
    }

    fn setting<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let value: String = self.with(|db| Ok(db.query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| row.get(0))?)).ok()?;
        serde_json::from_str(&value).ok()
    }
}
