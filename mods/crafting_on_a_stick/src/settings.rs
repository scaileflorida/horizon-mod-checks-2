//! The two config files, as the original's: `config/crafting_on_a_stick-common.toml` for what
//! the server does and `config/crafting_on_a_stick-client.toml` for the wheel.
use std::sync::RwLock;

use toml_edit::Value;

use crate::config_file::{Checked, Verdict, check};

pub const COMMON_TEXT: &str = "\
#Whether to store items in the crafting stations when they are closed
storeItems = true
";

pub const CLIENT_TEXT: &str = "\
#The kind of wheel to use, currently there are only \"round\" and \"list\"
wheelType = \"round\"
";

const STORE_ITEMS: &str = "storeItems";
const WHEEL_TYPE: &str = "wheelType";

/// The wheel's layouts (`WheelLayoutSupplier`); the polygonal one is unused in the original.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Layout {
    #[default]
    Round,
    List,
}

impl Layout {
    /// The one a right click switches to.
    pub fn next(self) -> Self {
        match self {
            Self::Round => Self::List,
            Self::List => Self::Round,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::List => "list",
        }
    }
}

/// Region threads read this while the config loader may be writing it.
static STORE: RwLock<bool> = RwLock::new(true);
static LAYOUT: RwLock<Layout> = RwLock::new(Layout::Round);

pub fn store_items() -> bool {
    *STORE.read().unwrap_or_else(|e| e.into_inner())
}

pub fn wheel_layout() -> Layout {
    *LAYOUT.read().unwrap_or_else(|e| e.into_inner())
}

pub fn set_wheel_layout(layout: Layout) {
    *LAYOUT.write().unwrap_or_else(|e| e.into_inner()) = layout;
}

/// Takes what a config file says, and gives back the file as it should be. A missing or unusable
/// value becomes the default.
pub fn load_common(text: &str) -> Checked {
    let (store_items, checked) = parse_store_items(text);
    *STORE.write().unwrap_or_else(|e| e.into_inner()) = store_items;
    checked
}

pub fn load_client(text: &str) -> Checked {
    let (layout, checked) = parse_layout(text);
    set_wheel_layout(layout);
    checked
}

fn parse_store_items(text: &str) -> (bool, Checked) {
    // The original also lets a word in quotes through, but then its game can't use it.
    let switch = |value: &Value| {
        let word = || value.as_str()?.to_ascii_lowercase().parse().ok();
        value.as_bool().or_else(word)
    };
    let checked = check(COMMON_TEXT, text, |_, value| right_if(switch(value).is_some()));
    (checked.get(STORE_ITEMS).and_then(switch).unwrap_or(true), checked)
}

/// Any word is right for the file. In any case of letters, and an unknown one is the round wheel,
/// as in the original.
fn parse_layout(text: &str) -> (Layout, Checked) {
    let checked = check(CLIENT_TEXT, text, |_, value| right_if(value.is_str()));
    let name = checked.get(WHEEL_TYPE).and_then(Value::as_str).unwrap_or_default();
    let layout = [Layout::Round, Layout::List]
        .into_iter()
        .find(|layout| layout.name().eq_ignore_ascii_case(name))
        .unwrap_or_default();
    (layout, checked)
}

fn right_if(right: bool) -> Verdict {
    if right { Verdict::Right } else { Verdict::Useless }
}

/// `text` with the wheel's layout changed.
pub fn with_layout(text: &str, layout: Layout) -> String {
    let mut checked = parse_layout(text).1;
    checked.set(WHEEL_TYPE, layout.name());
    checked.text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_files_hold_the_originals_defaults() {
        let (store_items, checked) = parse_store_items(COMMON_TEXT);
        assert!(store_items && checked.right);
        let (layout, checked) = parse_layout(CLIENT_TEXT);
        assert!(layout == Layout::Round && checked.right);
    }

    #[test]
    fn values_are_read_and_unusable_ones_are_the_default() {
        assert!(!parse_store_items("storeItems = false # off").0);
        let (store_items, checked) = parse_store_items("storeItems = 3");
        assert!(store_items && !checked.right);
        assert_eq!(checked.text, COMMON_TEXT);
        assert!(parse_store_items("").0);
        for (text, layout) in [
            ("wheelType = \"LIST\"", Layout::List),
            ("wheelType = \"square\"", Layout::Round),
            ("#wheelType = \"list\"", Layout::Round),
        ] {
            assert_eq!(parse_layout(text).0, layout, "{text}");
        }
    }

    #[test]
    fn a_changed_layout_is_all_that_changes() {
        let changed = with_layout(CLIENT_TEXT, Layout::List);
        assert_eq!(changed, CLIENT_TEXT.replace("= \"round\"", "= \"list\""));
        assert_eq!(with_layout(&changed, Layout::Round), CLIENT_TEXT);
        assert_eq!(with_layout("", Layout::List), changed);
    }
}
