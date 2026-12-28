//! What Java still has in memory of the ground, and what it has put away.
//!
//! A structure start answers with another box once it was saved and read back (`search::read_back`). Java also makes the
//! starts of ground nobody has been to, for nothing but an answer, and saves those. Horizon doesn't, so this mod keeps a
//! list of them, one file for each dimension. With `[regions]` on a chunk can be in memory where the one who answers
//! can't look: which chunks are is noted here as they come and go.
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

/// Ticks until Java has put away the starts it only made to answer a question.
const KEPT: i64 = 4;
/// How far around a chunk that is wanted in full Java keeps others in memory (`ChunkLevel.RADIUS_AROUND_FULL_CHUNK`).
const STARTS: i32 = 11;

/// Ground nobody has made, whose starts Java made to answer a question, then saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked {
    chunk: (i32, i32),
    reach: i32,
    since: i64,
    /// Whether it is known which of these chunks somebody came for before Java put them away.
    settled: bool,
}

impl Asked {
    fn read(line: &str) -> Option<Self> {
        let mut numbers = line.split(' ').map(str::parse::<i32>);
        let mut next = || numbers.next()?.ok();
        // Long put away: the server has stopped since.
        Some(Self { chunk: (next()?, next()?), reach: next()?, since: i64::MIN / 2, settled: true })
    }
}

/// One dimension's list.
#[derive(Default)]
struct Answers {
    asked: Vec<Asked>,
    /// Chunks of it that stayed in Java's memory, because somebody came for them at once.
    held: HashSet<(i32, i32)>,
}

/// By the dimension's folder, which tells worlds apart too.
static ASKED: Mutex<Option<HashMap<PathBuf, Answers>>> = Mutex::new(None);
/// Whether any list may have something that isn't settled, so that the usual tick only looks here.
static UNSETTLED: AtomicBool = AtomicBool::new(false);

fn list(folder: &Path) -> PathBuf {
    folder.join("data/wits-asked.txt")
}

fn with_asked<R>(folder: &Path, act: impl FnOnce(&mut Answers) -> R) -> R {
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    let here = asked.get_or_insert_default().entry(folder.to_owned()).or_insert_with(|| {
        let saved = std::fs::read_to_string(list(folder)).unwrap_or_default();
        Answers { asked: saved.lines().filter_map(Asked::read).collect(), held: HashSet::new() }
    });
    act(here)
}

/// Java makes the starts up to `reach` chunks around `chunk` now, for nothing but an answer.
pub fn asked_about(folder: &Path, chunk: (i32, i32), reach: i32, since: i64) {
    with_asked(folder, |Answers { asked, .. }| {
        if asked.iter().any(|a| a.chunk == chunk && a.reach >= reach) {
            return;
        }
        asked.push(Asked { chunk, reach, since, settled: false });
        UNSETTLED.store(true, Ordering::Release);
        let file = list(folder);
        let write = || {
            std::fs::create_dir_all(folder.join("data"))?;
            let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&file)?;
            writeln!(file, "{} {} {reach}", chunk.0, chunk.1)
        };
        if let Err(error) = write() {
            eprintln!("[wits] couldn't write {}: {error}", file.display());
        }
    });
}

/// Called every tick by whoever ticks a dimension. Java keeps the starts it made for an answer when somebody comes for that
/// ground, or for ground near it, before they are put away. `full` says whether a chunk is wanted in full.
pub fn settle(folder: &Path, now: i64, full: impl Fn(i32, i32) -> bool) {
    if !UNSETTLED.load(Ordering::Acquire) {
        return;
    }
    let mut lists = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(lists) = lists.as_mut() else { return };
    if let Some(Answers { asked, held }) = lists.get_mut(folder) {
        for a in asked.iter_mut().filter(|a| !a.settled && now - a.since >= KEPT - 1) {
            // Regions of one dimension each look for themselves, so it stays open for a moment.
            a.settled = now - a.since > KEPT;
            let around = a.reach + STARTS;
            let (x, z) = a.chunk;
            let square = |by: i32| (x - by..=x + by).flat_map(move |x| (z - by..=z + by).map(move |z| (x, z)));
            let wanted: Vec<_> = square(around).filter(|&(x, z)| full(x, z)).collect();
            held.extend(square(a.reach).filter(|c| {
                wanted.iter().any(|w| (w.0 - c.0).abs().max((w.1 - c.1).abs()) <= STARTS)
            }));
        }
    }
    let open = lists.values().any(|list| list.asked.iter().any(|a| !a.settled));
    UNSETTLED.store(open, Ordering::Release);
}

/// Whether Java made the starts of `chunk` for an earlier question and has put them away since.
pub fn left(folder: &Path, chunk: (i32, i32), now: i64) -> bool {
    let near = |a: &Asked| (a.chunk.0 - chunk.0).abs().max((a.chunk.1 - chunk.1).abs()) <= a.reach;
    with_asked(folder, |Answers { asked, held }| {
        !held.contains(&chunk) && asked.iter().any(|a| near(a) && now - a.since >= KEPT)
    })
}

/// The chunks in memory of each dimension, and whether each was made since the server started.
static LOADED: Mutex<Option<HashMap<String, HashMap<(i32, i32), bool>>>> = Mutex::new(None);

pub fn came(dimension: &str, [x, z]: [i32; 2], new: bool) {
    let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    let loaded = loaded.get_or_insert_default();
    // The name is only copied for the first chunk of a dimension.
    match loaded.get_mut(dimension) {
        Some(chunks) => _ = chunks.insert((x, z), new),
        None => _ = loaded.insert(dimension.to_owned(), HashMap::from([((x, z), new)])),
    }
}

pub fn went(dimension: &str, [x, z]: [i32; 2]) {
    let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(chunks) = loaded.as_mut().and_then(|loaded| loaded.get_mut(dimension)) {
        chunks.remove(&(x, z));
    }
}

/// The world is closed: nothing of it is in memory, and its lists are read again when it opens.
pub fn closed() {
    *LOADED.lock().unwrap_or_else(PoisonError::into_inner) = None;
    *ASKED.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

thread_local! {
    static SENT_ALONG: Cell<bool> = const { Cell::new(false) };
}

/// Notes whether the command this thread runs now is one of this mod's.
pub fn set_sent_along(ours: bool) {
    SENT_ALONG.set(ours);
}

pub fn sent_along() -> bool {
    SENT_ALONG.get()
}

/// Whether some region has the chunk in memory, and then whether it was made since the server started.
pub fn loaded(dimension: &str, chunk: (i32, i32)) -> Option<bool> {
    let loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    loaded.as_ref()?.get(dimension)?.get(&chunk).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests share the lists, and one empties them.
    static ONE: Mutex<()> = Mutex::new(());

    #[test]
    fn ground_asked_about_is_put_away_and_stays_so() {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let base = std::env::temp_dir().join(format!("wits-{}", std::process::id()));
        let (here, there) = (base.join("a"), base.join("b"));
        asked_about(&here, (100, -100), 8, 50);
        assert!(!left(&here, (108, -92), 50), "still loaded");
        assert!(left(&here, (108, -92), 54));
        assert!(!left(&here, (109, -100), 54), "too far");
        assert!(!left(&there, (100, -100), 54), "another world");
        asked_about(&here, (100, -100), 8, 90);
        assert!(left(&here, (100, -100), 91), "asking again brings nothing back");
        closed();
        assert!(left(&here, (108, -92), 0), "still known after a restart");
        assert_eq!(std::fs::read_to_string(list(&here)).unwrap(), "100 -100 8\n");
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn ground_somebody_comes_for_at_once_stays() {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let base = std::env::temp_dir().join(format!("wits-at-once-{}", std::process::id()));
        asked_about(&base, (0, 0), 0, 50);
        asked_about(&base, (40, 0), 0, 50);
        for now in 51..60 {
            settle(&base, now, |x, z| (x, z) == (11, -3));
        }
        assert!(!left(&base, (0, 0), 60));
        assert!(left(&base, (40, 0), 60));
        // Somebody who comes later finds it put away.
        asked_about(&base, (80, 0), 0, 60);
        settle(&base, 70, |_, _| false);
        settle(&base, 71, |x, z| (x, z) == (80, 0));
        assert!(left(&base, (80, 0), 71));
        closed();
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn a_spoilt_list_is_no_trouble() {
        assert_eq!(Asked::read("1 2"), None);
        assert_eq!(Asked::read("a 2 3"), None);
        assert_eq!(Asked::read(""), None);
        assert_eq!(Asked::read("-1 2 3").map(|a| (a.chunk, a.reach)), Some(((-1, 2), 3)));
    }

    #[test]
    fn chunks_are_known_while_they_are_in_memory() {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        came("a", [1, 2], true);
        came("a", [3, 4], false);
        assert_eq!(loaded("a", (1, 2)), Some(true));
        assert_eq!(loaded("a", (3, 4)), Some(false));
        assert_eq!(loaded("b", (1, 2)), None);
        went("a", [1, 2]);
        assert_eq!(loaded("a", (1, 2)), None);
        closed();
        assert_eq!(loaded("a", (3, 4)), None);
    }
}
