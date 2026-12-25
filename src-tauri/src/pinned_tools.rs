//! Tools and models that the scripts in `scripts/` install next to the engine.

use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Component {
    name: String,
    files: Vec<PinnedFile>,
}

#[derive(Deserialize)]
struct PinnedFile {
    to: String,
    unpack: Option<Unpack>,
}

#[derive(Deserialize)]
struct Unpack {
    to: String,
    needs: Vec<String>,
}

/// Names of the components in `list`, a file such as `dubbing-components.json`, that are not installed yet.
pub fn missing(list: &str, root: &Path) -> Vec<String> {
    let components: Vec<Component> = serde_json::from_str(list).expect("the list of components is valid");
    let is_there = |file: &PinnedFile| match &file.unpack {
        Some(unpack) => unpack.needs.iter().all(|name| root.join(&unpack.to).join(name).exists()),
        None => root.join(&file.to).is_file(),
    };
    components.into_iter().filter(|component| !component.files.iter().all(is_there)).map(|component| component.name).collect()
}
