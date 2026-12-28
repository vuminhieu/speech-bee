//! Finds and reads texts in a picture with the two PP-OCRv6 models. Only for texts that lie level, as subtitles do.

use super::screen_rows::{boxes, Rect};
use ort::{environment::Environment, session::Session, value::Tensor};
use std::{fs, path::Path};

const THREADS: usize = 4;
/// The finder wants sizes that are a multiple of this.
const GRID: usize = 32;
/// Height of a text for the reading model.
const TEXT_HEIGHT: usize = 48;

/// Blue, green and red of each pixel, row by row.
#[derive(Clone)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl Picture {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, pixels: vec![0; width * height * 3] }
    }

    /// Reads the binary kind with 8 bits for each colour, as ffmpeg writes it.
    pub fn from_ppm(file: &[u8]) -> Option<Self> {
        let mut parts = file.splitn(4, |b| b.is_ascii_whitespace());
        if parts.next()? != b"P6" {
            return None;
        }
        let mut number = || std::str::from_utf8(parts.next()?).ok()?.parse::<usize>().ok();
        let (width, height) = (number()?, number()?);
        let pixels = parts.next()?.strip_prefix(b"255\n")?;
        if pixels.len() != width * height * 3 || pixels.is_empty() {
            return None;
        }
        let pixels = pixels.chunks_exact(3).flat_map(|p| [p[2], p[1], p[0]]).collect();
        Some(Self { width, height, pixels })
    }

    pub fn part(&self, left: usize, top: usize, right: usize, bottom: usize) -> Self {
        let rows = (top..bottom).flat_map(|y| &self.pixels[(y * self.width + left) * 3..(y * self.width + right) * 3]);
        Self { width: right - left, height: bottom - top, pixels: rows.copied().collect() }
    }

    /// In another size, as the models get it: all of one colour, then all of the next.
    fn planes(&self, width: usize, height: usize, value: impl Fn(usize, f32) -> f32) -> Vec<f32> {
        // Each new pixel lies between two old ones, and takes from both.
        let between = |new: usize, old: usize| -> Vec<(usize, usize, f32)> {
            let step = old as f32 / new as f32;
            let place = |i| {
                let at = ((i as f32 + 0.5) * step - 0.5).clamp(0.0, (old - 1) as f32);
                let first = at as usize;
                (first, (first + 1).min(old - 1), at - first as f32)
            };
            (0..new).map(place).collect()
        };
        let (columns, rows) = (between(width, self.width), between(height, self.height));
        let mut planes = Vec::with_capacity(3 * width * height);
        for colour in 0..3 {
            let pixel = |x: usize, y: usize| f32::from(self.pixels[(y * self.width + x) * 3 + colour]);
            for &(above, below, down) in &rows {
                planes.extend(columns.iter().map(|&(left, right, along)| {
                    let row = |y| pixel(left, y) * (1.0 - along) + pixel(right, y) * along;
                    value(colour, row(above) * (1.0 - down) + row(below) * down)
                }));
            }
        }
        planes
    }
}

pub struct Reader {
    finder: Session,
    reader: Session,
    /// What the reading model can write. Its answer 0 means nothing, and comes before these.
    characters: Vec<String>,
}

impl Reader {
    pub fn new(environment: &Environment, models: &Path) -> Result<Self, String> {
        let load = |name: &str| {
            Session::builder(environment)
                .and_then(|b| Ok(b.with_intra_threads(THREADS)?))
                .and_then(|mut b| b.commit_from_file(models.join(name)))
                .map_err(|e| format!("không nạp được mô hình {name} ({e})"))
        };
        let list = fs::read_to_string(models.join("rec.yml")).map_err(|e| format!("không đọc được bảng chữ ({e})"))?;
        Ok(Self { finder: load("det.onnx")?, reader: load("rec.onnx")?, characters: characters(&list).ok_or("bảng chữ bị hỏng")? })
    }

    pub fn find(&mut self, picture: &Picture) -> Result<Vec<Rect>, String> {
        const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
        const SPREAD: [f32; 3] = [0.229, 0.224, 0.225];
        let fitting = |size: usize| ((size + GRID / 2) / GRID).max(1) * GRID;
        let (width, height) = (fitting(picture.width), fitting(picture.height));
        let input = picture.planes(width, height, |colour, value| (value / 255.0 - MEAN[colour]) / SPREAD[colour]);
        let found = run(&mut self.finder, input, width, height, |_, sureness| boxes(sureness, width)).map_err(|e| e.to_string())?;
        // Back to the size of the picture.
        let x = |x: usize| (x * picture.width + width / 2) / width;
        let y = |y: usize| (y * picture.height + height / 2) / height;
        let there = |r: Rect| Rect { left: x(r.left), top: y(r.top), right: x(r.right), bottom: y(r.bottom) };
        Ok(found.into_iter().map(there).filter(|r| r.width() >= 4 && r.height() >= 4).collect())
    }

    /// The text and how sure it is, 0.0..=1.0.
    pub fn read(&mut self, picture: &Picture) -> Result<(String, f32), String> {
        let width = ((picture.width * TEXT_HEIGHT) as f64 / picture.height as f64).round().max(TEXT_HEIGHT as f64) as usize;
        let input = picture.planes(width, TEXT_HEIGHT, |_, value| value / 127.5 - 1.0);
        let characters = &self.characters;
        run(&mut self.reader, input, width, TEXT_HEIGHT, |shape, answers| {
            let choices = *shape.last().expect("it has a shape") as usize;
            written(answers, choices, characters)
        })
        .map_err(|e| e.to_string())
    }
}

fn run<T>(model: &mut Session, input: Vec<f32>, width: usize, height: usize, read: impl FnOnce(&[i64], &[f32]) -> T) -> ort::Result<T> {
    let input = Tensor::from_array(([1, 3, height, width], input))?;
    let outputs = model.run(ort::inputs![input])?;
    let (shape, answer) = outputs[0].try_extract_tensor::<f32>()?;
    Ok(read(shape, answer))
}

/// The model says for each strip of the picture how likely each character is there. A character fills several strips.
fn written(answers: &[f32], choices: usize, characters: &[String]) -> (String, f32) {
    let mut text = String::new();
    let (mut sum, mut count, mut before) = (0.0, 0, 0);
    for strip in answers.chunks_exact(choices) {
        let (best, sureness) = strip.iter().copied().enumerate().fold((0, f32::MIN), |best, next| if next.1 > best.1 { next } else { best });
        if best != 0 && best != before {
            text.push_str(characters.get(best - 1).map_or(" ", String::as_str));
            sum += sureness;
            count += 1;
        }
        before = best;
    }
    (text, if count == 0 { 0.0 } else { sum / count as f32 })
}

/// The list in the description of the model: one line for each character, some in quotes.
fn characters(description: &str) -> Option<Vec<String>> {
    let (_, list) = description.split_once("character_dict:")?;
    let lines = list.lines().skip(1).map_while(|line| line.strip_prefix("  - "));
    let found: Vec<_> = lines
        .map(|line| match line.strip_prefix('\'').and_then(|line| line.strip_suffix('\'')) {
            Some(quoted) => quoted.replace("''", "'"),
            None => line.to_owned(),
        })
        .collect();
    (!found.is_empty()).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_of_characters_is_read() {
        let list = characters("PostProcess:\n  name: X\n  character_dict:\n  - ''''\n  - 𠅤\n  - '!'\n  - a\nOther: 1\n").unwrap();
        assert_eq!(list, ["'", "𠅤", "!", "a"]);
        assert_eq!(characters("nothing"), None);
    }

    #[test]
    fn strips_become_a_text() {
        let characters = ["先".to_owned(), "钱".to_owned()];
        // Nothing, 先 twice, nothing, 钱, nothing, 钱.
        let strips: Vec<f32> = [0, 1, 1, 0, 2, 0, 2].iter().flat_map(|&best| (0..3).map(move |i| if i == best { 0.8 } else { 0.1 })).collect();
        let (text, sureness) = written(&strips, 3, &characters);
        assert_eq!(text, "先钱钱");
        assert!((sureness - 0.8).abs() < 1e-5);
        assert_eq!(written(&[], 3, &characters), (String::new(), 0.0));
    }

    #[test]
    fn pictures_are_read_and_cut() {
        let picture = Picture::from_ppm(b"P6\n2 1\n255\n\x01\x02\x03\x04\x05\x06").unwrap();
        assert_eq!((picture.width, picture.height, picture.pixels.as_slice()), (2, 1, &[3, 2, 1, 6, 5, 4][..]));
        assert_eq!(picture.part(1, 0, 2, 1).pixels, [6, 5, 4]);
        assert_eq!(picture.planes(4, 1, |_, value| value)[..4], [3.0, 3.75, 5.25, 6.0]);
        assert!(Picture::from_ppm(b"").is_none() && Picture::from_ppm(b"P6\n2 1\n255\n\x01").is_none());
    }
}
