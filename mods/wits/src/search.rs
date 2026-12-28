//! Asking the game which structure starts hold a position.
//!
//! The mod API's own read merges overlapping starts of one structure, and gives up on chunks and
//! starts the server doesn't hold in memory. The mixin in `src/mixins/find_starts.rs` answers in its
//! place, but only while [`structures_at`] is asking on the same thread.
use std::cell::RefCell;

use mod_api::{LevelRef, ServerHost};

#[derive(Default)]
enum Question {
    #[default]
    None,
    Asked,
    Answered(Vec<String>),
}

thread_local! {
    static QUESTION: RefCell<Question> = const { RefCell::new(Question::None) };
}

/// Whether the read running now is this mod's.
pub fn asking() -> bool {
    QUESTION.with_borrow(|question| matches!(question, Question::Asked))
}

/// The mixin's answer: the structure of each start whose box holds the position.
pub fn answer(names: Vec<String>) {
    QUESTION.set(Question::Answered(names));
}

/// Run `read`, and take the answer the mixin gave during it.
fn ask(read: impl FnOnce()) -> Option<Vec<String>> {
    /// Takes the question back even when the read panics, so no later read is taken for ours.
    struct Asking;
    impl Drop for Asking {
        fn drop(&mut self) {
            QUESTION.with_borrow_mut(|question| {
                if matches!(question, Question::Asked) {
                    *question = Question::None;
                }
            });
        }
    }
    QUESTION.set(Question::Asked);
    let asking = Asking;
    read();
    drop(asking);
    match QUESTION.take() {
        Question::Answered(names) => Some(names),
        Question::None | Question::Asked => None,
    }
}

/// The structure of every start whose box holds `pos`, whether or not anyone has been there.
/// None past the edge of the world.
pub fn structures_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<Vec<String>> {
    ask(|| {
        level.structures_at(host, pos);
    })
}

/// Whether `pos` is beyond the last chunk a world can have, whose number is `last`.
pub fn past_the_edge(pos: [i32; 3], last: i32) -> bool {
    [pos[0], pos[2]].iter().any(|at| (at >> 4).abs() > last)
}

/// The lowest and highest corner of a box.
pub type Corners = [[i32; 3]; 2];

/// The box of a start that was saved and read back, from what its pieces' boxes are then. `made` is the box it was made
/// with and `pieces` its pieces' together: the first is wider for a structure that shapes the ground around it.
pub fn read_back(made: Corners, pieces: Corners, boxes: impl Iterator<Item = Corners>) -> Corners {
    let together = boxes.reduce(|a, b| {
        let corner = |i: usize, pick: fn(i32, i32) -> i32| std::array::from_fn(|n| pick(a[i][n], b[i][n]));
        [corner(0, i32::min), corner(1, i32::max)]
    });
    let Some(together) = together else {
        return made;
    };
    [0, 1].map(|i| std::array::from_fn(|n| together[i][n] + made[i][n] - pieces[i][n]))
}

/// How many chunks around a chunk Java works out the structure starts of when it makes that chunk.
pub const REACH: i32 = 11;

/// The chunk of the start `/locate` found, from the link in its answer.
pub fn located_chunk(answer: &str) -> Option<(i32, i32)> {
    let (_, link) = answer.split_once("/tp @s ")?;
    let mut numbers = link.split('"').next()?.split(' ');
    let (x, _, z) = (numbers.next()?, numbers.next()?, numbers.next()?);
    Some((x.parse::<i32>().ok()? >> 4, z.parse::<i32>().ok()? >> 4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_village_read_back_loses_the_height_kept_free_above_it() {
        // Two pieces, and 12 blocks around them because a village shapes the ground.
        let (pieces, made) = ([[0, 60, 0], [20, 80, 9]], [[-12, 48, -12], [32, 92, 21]]);
        let boxes = [[[0, 60, 0], [9, 66, 9]], [[12, 61, 0], [20, 70, 9]]];
        assert_eq!(read_back(made, pieces, boxes.into_iter()), [[-12, 48, -12], [32, 82, 21]]);
    }

    #[test]
    fn a_shipwreck_read_back_is_where_it_settled() {
        let made = [[0, 90, 0], [8, 98, 20]];
        assert_eq!(read_back(made, made, [[[0, 40, 0], [8, 48, 20]]].into_iter()), [[0, 40, 0], [8, 48, 20]]);
        assert_eq!(read_back(made, made, std::iter::empty()), made);
    }

    #[test]
    fn only_this_mods_own_read_is_answered() {
        assert!(!asking());
        let found = ask(|| {
            assert!(asking());
            answer(vec!["minecraft:mineshaft".into(); 2]);
            assert!(!asking());
        });
        assert_eq!(found.unwrap().len(), 2);
        assert!(!asking());
    }

    #[test]
    fn a_read_nobody_answers_is_not_an_empty_answer() {
        assert_eq!(ask(|| ()), None);
        assert!(!asking());
    }

    #[test]
    fn a_read_that_panics_leaves_no_question_behind() {
        let read = std::panic::catch_unwind(|| ask(|| panic!("on purpose")));
        assert!(read.is_err());
        assert!(!asking());
    }

    #[test]
    fn a_located_start_is_in_the_link() {
        let answer = r#"{"with":[{"click_event":{"action":"suggest_command","command":"/tp @s -496 ~ 560"}}]}"#;
        assert_eq!(located_chunk(answer), Some((-31, 35)));
        assert_eq!(located_chunk(r#"{"text":"Teleported"}"#), None);
    }
}
