//! The picture maker for resource packs: an entry `{ "type": "allthecompressed:stacking", "base": …, "overlay": …,
//! "sprite": … }` in an atlas file lays one picture over another. The mod's own pictures don't use it.
use mod_api::Tag;
use mod_api::{Identifier, ResourceReader, SpriteSourceOutput};
use std::sync::Mutex;

pub const SOURCE: &str = "allthecompressed:stacking";

/// A picture: how wide and high, and its red, green, blue and alpha.
struct Picture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn file(texture: &Identifier) -> String {
    format!("{}:textures/{}.png", texture.namespace(), texture.path())
}

fn read(resources: &dyn ResourceReader, name: &str) -> Option<Vec<u8>> {
    resources.read(&Identifier::parse(name).ok()?)
}

fn picture(bytes: &[u8]) -> Result<Picture, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("too large")?];
    let info = reader.next_frame(&mut pixels).map_err(|error| error.to_string())?;
    pixels.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::GrayscaleAlpha => {
            pixels.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect()
        }
        other => return Err(format!("unexpected colours {other:?}")),
    };
    Ok(Picture { width: info.width, height: info.height, rgba })
}

/// Whether the `.mcmeta` beside a picture says it moves.
fn moves(resources: &dyn ResourceReader, file: &str) -> bool {
    let about = read(resources, &format!("{file}.mcmeta"));
    about.is_some_and(|about| {
        serde_json::from_slice::<serde_json::Value>(&about).is_ok_and(|about| about.get("animation").is_some())
    })
}

/// One pixel over another, with the game's own rounding (`ARGB.alphaBlend`).
fn over(below: [u8; 4], above: [u8; 4]) -> [u8; 4] {
    let (under, on) = (u32::from(below[3]), u32::from(above[3]));
    if on == 0 {
        return below;
    }
    if on == 255 || under == 0 {
        return above;
    }
    let alpha = on + under * (255 - on) / 255;
    let mix = |i: usize| (u32::from(above[i]) * on + u32::from(below[i]) * (alpha - on)) / alpha;
    [mix(0), mix(1), mix(2), alpha].map(|value| value.min(255) as u8)
}

fn stack(resources: &dyn ResourceReader, files: [(&str, Vec<u8>); 2]) -> Result<Picture, String> {
    for ((file, _), what) in files.iter().zip(["Base", "Overlay"]) {
        if moves(resources, file) {
            return Err(format!("{what} texture may not be animated"));
        }
    }
    let [mut base, overlay] = [picture(&files[0].1)?, picture(&files[1].1)?];
    if (base.width, base.height) != (overlay.width, overlay.height) {
        return Err("Input textures have mismatched sizes".into());
    }
    for (below, above) in base.rgba.chunks_exact_mut(4).zip(overlay.rgba.chunks_exact(4)) {
        let mixed = over([below[0], below[1], below[2], below[3]], [above[0], above[1], above[2], above[3]]);
        below.copy_from_slice(&mixed);
    }
    Ok(base)
}

/// Why an entry adds nothing, as loud as the original says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    Warning(String),
    Error(String),
}

/// What went wrong and isn't in the log yet. A mod has no log of its own: the mixin `said` writes these.
static UNSAID: Mutex<Vec<Trouble>> = Mutex::new(Vec::new());

pub fn say(trouble: Trouble) {
    UNSAID.lock().unwrap_or_else(|broken| broken.into_inner()).push(trouble);
}
pub fn unsaid() -> Vec<Trouble> {
    std::mem::take(&mut UNSAID.lock().unwrap_or_else(|broken| broken.into_inner()))
}

/// What one entry adds to the atlas, or why it adds nothing.
pub fn sprite(config: &Tag, resources: &dyn ResourceReader) -> Result<SpriteSourceOutput, Trouble> {
    let field = |name: &str| match config.get(name) {
        Some(Tag::String(text)) => {
            let text = text.to_string_lossy();
            Identifier::parse(&text).map_err(|_| Trouble::Error(format!("Not a valid id: {text}")))
        }
        _ => Err(Trouble::Error(format!("No key {name}"))),
    };
    let (base, overlay, sprite) = (file(&field("base")?), file(&field("overlay")?), field("sprite")?);
    let below = read(resources, &base)
        .ok_or_else(|| Trouble::Warning(format!("Missing base source texture: {base}")))?;
    let above = read(resources, &overlay)
        .ok_or_else(|| Trouble::Warning(format!("Missing overlay source texture: {overlay}")))?;
    let made = stack(resources, [(&base, below), (&overlay, above)]);
    let made = made
        .map_err(|error| Trouble::Error(format!("Failed to create stacked texture '{sprite}': {error}")))?;
    Ok(SpriteSourceOutput::Pixels { sprite, width: made.width, height: made.height, rgba: made.rgba })
}
