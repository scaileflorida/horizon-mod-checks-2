//! Crafting On A Stick for Horizon: workbenches carried as items. Using one opens its vanilla
//! menu where the player stands (`PlayerRef::open_station`); it stays open while the player
//! carries it. The crafting table keeps its grid in the item between uses, and the anvil wears
//! the item in place of a block.
//!
//! A port of OfekN's Crafting On A Stick (GPL-3.0). It began as DrDth's Horizon port of the
//! 1.21.0 version; `MOD.md` says what changed.
use mod_api::{
    AnvilCraftPostEvent, ClientHost, ClientTickPreEvent, Component, Compound, Config, ConfigFile,
    ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, Flow, GameRuleValue, Hand, Hooks, Host, HostSide,
    HostTransaction, InputKeyEvent, InteractionResult, ItemKey, ItemPart, ItemPlace, ItemResource,
    ItemStack, ItemTossEvent, LevelRef, LevelTickPostEvent, MenuReplace, PlayerLoggedInEvent, RandomSource,
    RegisterConfigsEvent, Registrar, RegistrationContext, RenderFramePreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenRenderPostEvent, ServerHost, StationClosingEvent, Tag,
    Text, UseItemEvent,
};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

use config_file::Shared;

pub mod config_file;
mod settings;
mod wheel;

/// The players a region sent to another dimension, for the mixin `leaving`.
static LEFT: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());

/// `player` left for another dimension from a region, where Horizon closes their menu first.
/// Without regions it doesn't, see `close_travelled`.
pub fn left(player: u128) {
    LEFT.lock().unwrap().insert(player);
}

const ID: &str = "crafting_on_a_stick";

/// A stick: its item, the vanilla menu it opens and that menu's input slots.
struct Station {
    path: &'static str,
    menu: &'static str,
    inputs: std::ops::Range<usize>,
}

impl Station {
    /// The menu slot of the result.
    fn result(&self) -> usize {
        if self.inputs.start == 0 { self.inputs.end } else { 0 }
    }

    /// The menu slot where the player's own slots begin, one after the last of the station's:
    /// the crafting table's result comes first, the others' last.
    fn own_slots(&self) -> usize {
        self.inputs.end + usize::from(self.inputs.start == 0)
    }
}

/// The player's own slots as every menu lists them: the main inventory, then the hotbar.
fn menu_inventory() -> impl Iterator<Item = u32> {
    (9..36).chain(0..9)
}

const fn station(
    path: &'static str,
    menu: &'static str,
    inputs: std::ops::Range<usize>,
) -> Station {
    Station { path, menu, inputs }
}

/// In the original's order.
static STATIONS: [Station; 9] = [
    // Slot 0 of the crafting table is its result.
    station(CRAFTING_TABLE, "minecraft:crafting", 1..10),
    station("loom", "minecraft:loom", 0..3),
    station("grindstone", "minecraft:grindstone", 0..2),
    station("cartography_table", "minecraft:cartography_table", 0..2),
    station("stonecutter", "minecraft:stonecutter", 0..1),
    station("smithing_table", "minecraft:smithing", 0..3),
    station("anvil", "minecraft:anvil", 0..2),
    station("chipped_anvil", "minecraft:anvil", 0..2),
    station("damaged_anvil", "minecraft:anvil", 0..2),
];

const CRAFTING_TABLE: &str = "crafting_table";

/// The anvils, from whole to worn out: each wear takes one step.
const ANVILS: [&str; 3] = ["anvil", "chipped_anvil", "damaged_anvil"];

/// How likely an anvil on a stick wears each time it is used.
const BREAK_CHANCE: f32 = 0.12;

/// The value of `key` in `compound`.
fn field<'a>(compound: &'a Compound, key: &str) -> Option<&'a Tag> {
    compound
        .iter()
        .find(|(k, _)| k.to_string_lossy() == key)
        .map(|(_, v)| v)
}

/// The stacks `stack` keeps in its `minecraft:container` component, by the menu slot each goes
/// in; empty when none.
fn stored(host: &dyn Host, stack: &ItemStack) -> Vec<Option<ItemStack>> {
    let mut slots = Vec::new();
    let Some(Tag::List(entries)) = stack.get(&Container) else {
        return slots;
    };
    for entry in &entries {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        let (Some(Tag::Int(slot)), Some(Tag::Compound(item))) =
            (field(entry, "slot"), field(entry, "item"))
        else {
            continue;
        };
        // `ItemContainerContents` holds slots 0 to 255.
        let Some(slot) = usize::try_from(*slot).ok().filter(|slot| *slot < 256) else {
            continue;
        };
        if slots.len() <= slot {
            slots.resize(slot + 1, None);
        }
        slots[slot] = ItemStack::from_nbt(host, item);
    }
    slots
}

/// The `minecraft:container` component, as raw NBT.
struct Container;

impl Component for Container {
    type Value = Tag;
    fn id(&self) -> &str {
        "minecraft:container"
    }
    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }
    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// `stack` keeping `slots` in its `minecraft:container` component, or without the component
/// when all are empty (`ItemStack.remove(DataComponents.CONTAINER)`).
fn with_stored(
    host: &dyn Host,
    stack: &ItemStack,
    slots: &[Option<ItemStack>],
) -> Option<ItemStack> {
    let mut entries = Vec::new();
    for (slot, item) in slots.iter().enumerate() {
        let Some(item) = item else { continue };
        let mut entry = Compound::new();
        entry.insert("slot".into(), Tag::Int(slot as i32));
        entry.insert("item".into(), Tag::Compound(item.to_nbt(host)?));
        entries.push(Tag::Compound(entry));
    }
    let mut changed = stack.clone();
    if entries.is_empty() {
        changed.remove(&Container);
    } else {
        changed.set(&Container, Tag::List(entries)).ok()?;
    }
    Some(changed)
}

/// `stack` as another item, its components kept (`ItemStack.transmuteCopy`).
fn transmute(host: &dyn Host, stack: &ItemStack, item: ItemKey) -> Option<ItemStack> {
    let mut nbt = stack.to_nbt(host)?;
    nbt.insert("id".into(), Tag::String(item.id(host).as_str().into()));
    ItemStack::from_nbt(host, &nbt)
}

/// Replaces the one item in `place` with `stack`. Says whether it did.
fn put(host: &mut dyn ServerHost, place: &ItemPlace, stack: &ItemStack) -> bool {
    let resource = ItemResource::of(stack);
    host.transaction(|host, tx| match place.exchange(host, tx, &resource, 1) {
        1 => Ok(()),
        _ => Err(()),
    })
    .is_ok()
}

/// `Item.canFitInsideContainerItems`: anything but a shulker box.
fn fits_inside_containers(host: &dyn Host, stack: &ItemStack) -> bool {
    !stack.item().id(host).ends_with("shulker_box")
}

/// Inventory slots by `ItemPlace::PlayerSlot`'s numbers: the main 36, the armour, the off hand
/// (`Player.getInventory`, as the mod searches it).
fn inventory_slots() -> impl Iterator<Item = i32> {
    (0..36).chain(100..=103).chain([-106])
}

/// Whether `player` is in `level` and in the part of it that ticks now. With regions on, every
/// region of a level ends its own tick and finds the players of the others too, but can't touch
/// what they carry. Only the region that holds a player knows their selected slot.
fn ticks_here(host: &dyn ServerHost, player: u128, level: LevelRef) -> bool {
    host.player(player).is_some_and(|player| {
        player.level(host) == Some(level) && player.selected_slot(host).is_some()
    })
}

/// What a player has open from this mod.
#[derive(Clone, Copy)]
struct Open {
    window: i32,
    /// The item it was opened with.
    item: ItemKey,
    /// Where the player opened it, and whether they have left that dimension with it open.
    level: LevelRef,
    travelled: bool,
}

/// What the mod and its item parts share.
#[derive(Default)]
struct State {
    /// Item key by item path, from `register`.
    items: OnceLock<HashMap<&'static str, ItemKey>>,
    /// The station each player has open, by UUID.
    open: Mutex<HashMap<u128, Open>>,
    /// The stick each player asked to open in this tick, by UUID: its place and item.
    asked: Mutex<HashMap<u128, (ItemPlace, ItemKey)>>,
    /// The players whose menu closed this tick because they died (`dies_with`).
    died: Mutex<HashSet<u128>>,
    /// Where each player's grid went that closed this tick, and in which dimension.
    kept: Mutex<HashMap<u128, (ItemPlace, LevelRef)>>,
}

#[derive(Default)]
pub struct Mod {
    state: Arc<State>,
    wheel: wheel::Wheel,
}

impl State {
    fn key(&self, path: &str) -> Option<ItemKey> {
        self.items.get()?.get(path).copied()
    }

    /// The item path of `key`, when it is one of this mod's.
    fn path(&self, key: ItemKey) -> Option<&'static str> {
        self.items
            .get()?
            .iter()
            .find(|(_, k)| **k == key)
            .map(|(p, _)| *p)
    }

    /// The items that keep a station of `path` open: the item itself, every anvil for an anvil.
    fn keep(&self, path: &str) -> Vec<ItemKey> {
        let family: &[&str] = if ANVILS.contains(&path) {
            &ANVILS
        } else {
            &[path]
        };
        family.iter().filter_map(|p| self.key(p)).collect()
    }

    /// `player` uses the stick `item` in `place`. It opens at the end of the same tick
    /// (`open_asked`): in a player's own turn Horizon 0342a42 opens a menu with the items of
    /// somebody else in its lower half. Its newer code doesn't (0d5d3d8d).
    fn ask(&self, player: u128, place: ItemPlace, item: ItemKey) {
        // The first one counts, as using a second stick does nothing while a menu is open.
        self.asked
            .lock()
            .unwrap()
            .entry(player)
            .or_insert((place, item));
    }

    /// Opens what the players in `level` asked for. With regions, each region does so for its own.
    fn open_asked(&self, host: &mut dyn ServerHost, level: LevelRef) {
        let players: Vec<u128> = self.asked.lock().unwrap().keys().copied().collect();
        for player in players {
            if !ticks_here(host, player, level) {
                continue;
            }
            let Some((place, item)) = self.asked.lock().unwrap().remove(&player) else {
                continue;
            };
            if let Some(stack) = place.stack(host).filter(|stack| stack.item() == item) {
                self.open(host, player, place, &stack);
            }
        }
    }

    /// A player who changes dimension takes no menu along: what is in it goes back to their
    /// inventory, not into the stick (`Player.remove`, whose player `isRemoved`). Horizon 0342a42
    /// forgets a station's items there, and a mod can't close one: a menu of the mod's own takes
    /// its place and closes at once.
    fn close_travelled(&self, host: &mut dyn ServerHost, level: LevelRef) {
        let elsewhere: Vec<u128> = self
            .open
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, open)| open.level != level)
            .map(|(player, _)| *player)
            .collect();
        for player in elsewhere {
            if !ticks_here(host, player, level) {
                continue;
            }
            if let Some(open) = self.open.lock().unwrap().get_mut(&player) {
                open.travelled = true;
            }
            let _ = host.open_menu(
                player,
                1,
                Text::literal(""),
                Vec::new(),
                MenuReplace::CloseFirst,
            );
            host.close_menu(player);
            // Gone already when the menu closed.
            self.open.lock().unwrap().remove(&player);
        }
    }

    /// With regions, the menu of a player who changes dimension has closed before Horizon says
    /// where they go, and the grid went into the stick. It comes out again where they arrive, for
    /// `close_travelled`.
    fn take_out_travelled(&self, host: &mut dyn ServerHost, level: LevelRef) {
        let kept = self.kept.lock().unwrap().clone();
        for (player, (place, before)) in kept {
            if !ticks_here(host, player, level) {
                continue;
            }
            self.kept.lock().unwrap().remove(&player);
            if !LEFT.lock().unwrap().remove(&player) || level == before {
                continue;
            }
            if let Some(stack) = place.stack(host).filter(|stack| self.path(stack.item()).is_some()) {
                self.open(host, player, place, &stack);
                if let Some(open) = self.open.lock().unwrap().get_mut(&player) {
                    open.level = before;
                }
            }
        }
    }

    /// The menus of those who died in `level` this tick have closed.
    fn forget_died(&self, host: &dyn ServerHost, level: LevelRef) {
        self.died
            .lock()
            .unwrap()
            .retain(|player| !ticks_here(host, *player, level));
    }

    /// Opens the station of the item `stack` for `player`, the one in `place`: its stored grid
    /// goes into the menu and leaves the item. Nothing happens while one is open, which only a
    /// late packet from the wheel can ask for (`openContainer`).
    fn open(&self, host: &mut dyn ServerHost, player: u128, place: ItemPlace, stack: &ItemStack) {
        let Some(path) = self.path(stack.item()) else {
            return;
        };
        let Some(station) = STATIONS.iter().find(|station| station.path == path) else {
            return;
        };
        if self.open.lock().unwrap().contains_key(&player) {
            return;
        }
        let Some(menu_key) = host
            .menu_keys()
            .into_iter()
            .find(|key| key.id(host) == station.menu)
        else {
            return;
        };
        let Some(handle) = host.player(player) else {
            return;
        };
        let Some(level) = handle.level(host) else {
            return;
        };
        // What the crafting table kept from its last use.
        let mut inputs = stored(host, stack);
        // Something in the result's place, which only a command or another mod can store, shows
        // as the result. A crafting table works out its result again for each slot after it.
        let result = match (station.result(), inputs.len()) {
            (0, 1) => inputs.first().cloned(),
            (0, _) => None,
            (place, _) => inputs.get(place).cloned(),
        };
        // More than the station has slots for, which only a command or another mod can store.
        let beyond = inputs.split_off(station.own_slots().min(inputs.len()));
        inputs.truncate(station.inputs.end);
        inputs.drain(..station.inputs.start.min(inputs.len()));
        // One more than there are inputs is the result, for the mixin `result`.
        if let Some(result) = result {
            inputs.resize(station.inputs.len(), None);
            inputs.push(result);
        }
        // The item is emptied before the menu gets its stacks: they are never in both.
        let emptied = stack
            .get(&Container)
            .and_then(|_| with_stored(host, stack, &[]));
        if stack.get(&Container).is_some()
            && !emptied
                .as_ref()
                .is_some_and(|emptied| put(host, &place, emptied))
        {
            return;
        }
        // The original fills the menu's slots in order and doesn't stop at the station's: the
        // rest goes over what the player carries, empty places too. The stick keeps its slot.
        // Done before the menu opens, so it opens showing them.
        let mut carried = Vec::new();
        if !beyond.is_empty() {
            let before = handle.inventory_slots(host).unwrap_or_default();
            for (slot, item) in menu_inventory().zip(beyond) {
                if matches!(place, ItemPlace::PlayerSlot { slot: own, .. } if own == slot as i32) {
                    continue;
                }
                if handle.set_inventory_slot(host, slot, item).is_ok() {
                    let was = before.iter().find(|(at, _)| *at == slot);
                    carried.push((slot, was.map(|(_, stack)| stack.clone())));
                }
            }
        }
        let Ok(Some(window)) = handle.open_station(host, menu_key, inputs, self.keep(path)) else {
            for (slot, was) in carried {
                let _ = handle.set_inventory_slot(host, slot, was);
            }
            if emptied.is_some() {
                put(host, &place, stack);
            }
            return;
        };
        self.open.lock().unwrap().insert(
            player,
            Open {
                window,
                item: stack.item(),
                level,
                travelled: false,
            },
        );
    }

    /// Whether a menu of this mod closes for `player` because they died and dropped the stick. In
    /// the original it closes a moment after everything they carried has dropped, and what was in
    /// it goes back to that inventory, which nobody gets any more: it is lost. With keepInventory
    /// they still carry the stick, so the menu stays open until they come back.
    fn dies_with(&self, host: &mut dyn ServerHost, player: u128, item: ItemKey) -> bool {
        let dead = host
            .player(player)
            .is_some_and(|player| player.entity().is_alive(host) == Some(false));
        if !dead || host.game_rule("minecraft:keep_inventory") != Ok(GameRuleValue::Bool(false)) {
            return false;
        }
        let keep = self.path(item).map(|path| self.keep(path)).unwrap_or_default();
        !keep
            .into_iter()
            .any(|key| self.find(host, player, key, |_| true).is_some())
    }

    /// The first stack of `item` in the player's inventory that `accept` takes, and its place.
    fn find(
        &self,
        host: &mut dyn ServerHost,
        player: u128,
        item: ItemKey,
        accept: impl Fn(&ItemStack) -> bool,
    ) -> Option<(ItemPlace, ItemStack)> {
        inventory_slots().find_map(|slot| {
            let place = ItemPlace::PlayerSlot { player, slot };
            let stack = place.stack(host)?;
            (stack.item() == item && accept(&stack)).then_some((place, stack))
        })
    }
}

/// Using a station on a stick opens it.
struct Stick(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for Stick {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        // The slot itself, not the hand: a creative hand keeps what an exchange takes.
        let slot = match event.hand {
            Hand::Main => host.player(event.player)?.selected_slot(host)? as i32,
            Hand::Off => -106,
        };
        let place = ItemPlace::PlayerSlot {
            player: event.player,
            slot,
        };
        self.0.ask(event.player, place, event.stack.item());
        // The client answered `Consume`, so the hand doesn't swing.
        Some(InteractionResult::Success)
    }
}

const COMMON_FILE: &str = "crafting_on_a_stick-common.toml";
const CLIENT_FILE: &str = "crafting_on_a_stick-client.toml";

fn load_config(host: HostSide, config: &ConfigFile) {
    if config.mod_id != ID {
        return;
    }
    let (name, checked) = match config.kind {
        ConfigKind::Common => (COMMON_FILE, settings::load_common(&config.text)),
        ConfigKind::Client => (CLIENT_FILE, settings::load_client(&config.text)),
        _ => return,
    };
    let files = match host {
        HostSide::Server(host) => host.config_files(),
        HostSide::Client(host) => host.config_files(),
    };
    config_file::put_right(&Shared { mod_id: ID, files }, ID, name, &config.text, &checked);
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let mut items = HashMap::new();
        for Station { path, .. } in &STATIONS {
            let key = registrar.item_key(&format!("{ID}:{path}"));
            registrar.item_part(key, Stick(self.state.clone()));
            items.insert(*path, key);
        }
        let _ = self.state.items.set(items);
        self.wheel.register(registrar, self.state.clone());
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        self.wheel.tick(&self.state, host);
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        self.wheel.frame(host);
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            self.state.forget_died(host, event.level);
            self.state.take_out_travelled(host, event.level);
            self.state.close_travelled(host, event.level);
            self.state.open_asked(host, event.level);
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        self.wheel.key(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        self.wheel.press(host, event)
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        self.wheel.release(host, event)
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        self.wheel.render(&self.state, host, event);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        for (kind, text) in [
            (ConfigKind::Common, settings::COMMON_TEXT),
            (ConfigKind::Client, settings::CLIENT_TEXT),
        ] {
            event.configs.push(Config::new(ID, kind, text));
        }
    }

    fn config_loading(&self, host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        load_config(host, event.config);
    }

    fn config_reloading(&self, host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        load_config(host, event.config);
    }

    /// A player who left with a station open has none now: leaving doesn't fire
    /// `station_closing`.
    fn player_logged_in(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        self.state.open.lock().unwrap().remove(&event.player);
        self.state.asked.lock().unwrap().remove(&event.player);
        self.state.died.lock().unwrap().remove(&event.player);
        self.state.kept.lock().unwrap().remove(&event.player);
        LEFT.lock().unwrap().remove(&event.player);
    }

    /// What a player held on the pointer when they died with a menu open is lost too (`dies_with`).
    fn item_toss(&self, _: &mut dyn ServerHost, event: &mut ItemTossEvent) -> Flow {
        if self.state.died.lock().unwrap().contains(&event.player) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// `CraftingMenu.removed` of the mod: the grid goes into the first crafting table on a
    /// stick that holds none, unless nothing in it can go into a container item or the config
    /// says not to.
    fn station_closing(&self, host: &mut dyn ServerHost, event: &mut StationClosingEvent<'_>) {
        let Some(open) = self.state.open.lock().unwrap().remove(&event.player) else {
            return;
        };
        if open.window != event.window {
            return;
        }
        if self.state.dies_with(host, event.player, open.item) {
            event.inputs.fill(None);
            // What is on the pointer is thrown right after this.
            self.state.died.lock().unwrap().insert(event.player);
            return;
        }
        if self.state.path(open.item) != Some(CRAFTING_TABLE) {
            return;
        }
        if open.travelled || !settings::store_items() {
            return;
        }
        let kept: Vec<Option<ItemStack>> = event
            .inputs
            .iter()
            .map(|slot| {
                slot.clone()
                    .filter(|stack| fits_inside_containers(host, stack))
            })
            .collect();
        if kept.iter().all(Option::is_none) {
            return;
        }
        let Some((place, stack)) = self.state.find(host, event.player, open.item, |stack| {
            stack.get(&Container).is_none()
        }) else {
            return;
        };
        // By menu slot, so the result slot's place comes first.
        let by_menu_slot: Vec<_> = std::iter::once(None).chain(kept.iter().cloned()).collect();
        let Some(filled) = with_stored(host, &stack, &by_menu_slot) else {
            return;
        };
        if put(host, &place, &filled) {
            LEFT.lock().unwrap().remove(&event.player);
            self.state.kept.lock().unwrap().insert(event.player, (place, open.level));
            for (slot, kept) in event.inputs.iter_mut().zip(&kept) {
                if kept.is_some() {
                    *slot = None;
                }
            }
        }
    }

    /// `AnvilMenu.onTake` of the mod: the anvil on a stick wears in place of a block, one step
    /// in `BREAK_CHANCE`, and its sound plays where the player stands.
    fn anvil_craft_post(&self, host: &mut dyn ServerHost, event: &mut AnvilCraftPostEvent<'_>) {
        let Some(open) = self.state.open.lock().unwrap().get(&event.player).copied() else {
            return;
        };
        if !self
            .state
            .path(open.item)
            .is_some_and(|p| ANVILS.contains(&p))
        {
            return;
        }
        let Some(player) = host.player(event.player) else {
            return;
        };
        let Some(level) = player.level(host) else {
            return;
        };
        let creative = player.is_creative(host).unwrap_or(false);
        let mut broke = false;
        if !creative
            && level
                .with_random(host, |random| random.next_float())
                .is_some_and(|roll| roll < BREAK_CHANCE)
        {
            // The most worn anvil goes first, as the mod searches.
            for (k, path) in ANVILS.iter().enumerate().rev() {
                let Some(key) = self.state.key(path) else {
                    continue;
                };
                let Some((place, stack)) = self.state.find(host, event.player, key, |_| true)
                else {
                    continue;
                };
                let next = ANVILS.get(k + 1).and_then(|p| self.state.key(p));
                let worn = next.and_then(|next| transmute(host, &stack, next));
                match &worn {
                    Some(worn) => {
                        put(host, &place, worn);
                    }
                    None => {
                        let gone = ItemResource::of(&stack);
                        let _ =
                            host.transaction(|host, tx| match place.extract(host, tx, &gone, 1) {
                                1 => Ok(()),
                                _ => Err(()),
                            });
                    }
                }
                broke = next.is_none();
                break;
            }
        }
        let _ = level.level_event(host, if broke { 1029 } else { 1030 }, event.pos, 0);
    }
}
