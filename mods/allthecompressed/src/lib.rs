//! AllTheCompressed for Horizon.
//!
//! The blocks themselves are data, written by tools/compressed-blocks/generate.py. This is what data can't say: how
//! many blocks one holds, blocks that slow you down, logs lying down on a map, who spawns on magma, and the picture maker
//! for resource packs.
use mod_api::{
    BlockJumpFactorEvent, BlockKey, BlockPart, BlockSpeedFactorEvent, ClientHost, Hooks, Host,
    HostBlockStates, ItemPart, LoopContext, MapColorEvent, MobSpawnPlacementCheckEvent, RegisterSpriteSourcesEvent, Registrar,
    RegistrationContext, SpawnCheck, SpawnReason, SpriteSourceReadEvent, Text, TooltipEvent,
};
use std::cell::Cell;
use std::sync::OnceLock;

pub mod computer;
pub mod names;
pub mod numbers;
pub mod stacking;

const ID: &str = "allthecompressed";
/// How often a block can be compressed.
pub const TIERS: u32 = 9;

thread_local! {
    /// Whether fire hurts the mob the game is about to ask about (`EntityType.fireImmune`), told by the mixin `who`.
    static FIREPROOF: Cell<bool> = const { Cell::new(false) };
}
pub fn asked_about(fireproof: bool) {
    FIREPROOF.set(fireproof);
}

/// The ids of a block's compressed versions, the least first.
fn tiers(name: &str) -> impl Iterator<Item = String> + '_ {
    (1..=TIERS).map(move |tier| format!("{ID}:{name}_{tier}x"))
}

/// How many blocks a compressed one holds, as Java writes it on this computer (`NumberFormat.getInstance`).
pub fn quantity(tier: u32, (zero, between, group): numbers::Style) -> String {
    let digits = 9u32.pow(tier).to_string();
    let mut out = String::new();
    for (i, digit) in digits.bytes().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(group) {
            out.extend(between);
        }
        let value = u32::from(digit - b'0');
        out.push(char::from_u32(u32::from(zero) + value).unwrap_or('?'));
    }
    out
}

/// Whether this is compressed magma.
pub fn is_hot(block: &str) -> bool {
    let name = block.strip_prefix(ID).and_then(|name| name.strip_prefix(':'));
    let hot = |name: &str| names::HOT.iter().any(|hot| name.starts_with(hot));
    name.and_then(|name| name.rsplit_once('_')).is_some_and(|(name, _)| hot(name))
}

/// Whether magma turns a mob away. A spawner never asks what is below.
fn refuses(fireproof: bool, reason: SpawnReason) -> bool {
    !matches!(reason, SpawnReason::Spawner | SpawnReason::TrialSpawner) && !fireproof
}

/// The tooltip line of one tier.
struct Holds(String);

#[mod_api::horizon_part]
impl ItemPart for Holds {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let line = Text::translate(
            "tooltip.allthecompressed.quantity",
            vec![Text::literal(self.0.clone())],
        );
        // The colour every line has that doesn't name one.
        event.lines.push((line, u32::MAX));
    }
}

/// Slows what walks on it, as honey and soul sand do.
struct Slows {
    speed: f32,
    jump: f32,
}

#[mod_api::horizon_part]
impl BlockPart for Slows {
    fn block_speed_factor(&self, _: &dyn LoopContext, event: &mut BlockSpeedFactorEvent) {
        event.factor = self.speed;
    }
    fn block_jump_factor(&self, _: &dyn LoopContext, event: &mut BlockJumpFactorEvent) {
        event.factor = self.jump;
    }
}

/// Shows its bark on a map when it lies down.
struct Bark(u8);

#[mod_api::horizon_part]
impl BlockPart for Bark {
    fn map_color(&self, host: &dyn Host, event: &mut MapColorEvent) {
        let states = host.block_states();
        if matches!(event.state.property(&states, "axis"), Ok(Some("x" | "z"))) {
            event.color = self.0;
        }
    }
}

#[derive(Default)]
pub struct AllTheCompressed {
    /// The compressed magma blocks.
    hot: OnceLock<Vec<BlockKey>>,
}

#[mod_api::horizon_mod]
impl Hooks for AllTheCompressed {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let style = computer::style(&computer::place());
        for name in names::COMPRESSED.iter().chain(names::WAITING) {
            for (id, tier) in tiers(name).zip(1..) {
                let item = registrar.item_key(&id);
                registrar.item_part(item, Holds(quantity(tier, style)));
            }
        }
        for &(name, speed, jump) in names::FACTORS {
            for id in tiers(name) {
                let block = registrar.block_key(&id);
                registrar.block_part(block, Slows { speed, jump });
            }
        }
        for &(name, colour) in names::LYING_COLOUR {
            for id in tiers(name) {
                let block = registrar.block_key(&id);
                registrar.block_part(block, Bark(colour));
            }
        }
        let hot = names::HOT.iter().flat_map(|name| tiers(name));
        let _ = self
            .hot
            .set(hot.map(|id| registrar.block_key(&id)).collect());
    }

    fn register_sprite_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterSpriteSourcesEvent<'_>,
    ) {
        event.sources.push(stacking::SOURCE.into());
    }

    fn sprite_source_read(&self, _: &RegistrationContext, event: &mut SpriteSourceReadEvent<'_>) {
        if event.source != stacking::SOURCE {
            return;
        }
        match stacking::sprite(event.config, event.resources) {
            Ok(sprite) => event.output.push(sprite),
            Err(trouble) => stacking::say(trouble),
        }
    }

    fn mob_spawn_placement_check(
        &self,
        host: &dyn Host,
        event: &mut MobSpawnPlacementCheckEvent<'_>,
    ) {
        if !event.default_result || !refuses(FIREPROOF.get(), event.reason) {
            return;
        }
        let below = [event.pos.x, event.pos.y - 1, event.pos.z];
        let on = event.level.block(host, below);
        if on.is_none_or(|on| self.hot.get().is_none_or(|hot| !hot.contains(&on))) {
            return;
        }
        // What the game lets into water swims there, and doesn't look at the ground.
        let at = [event.pos.x, event.pos.y, event.pos.z];
        // Horizon answers nothing for flowing water.
        let swims = event.level.fluid_state(host, at).is_none_or(|fluid| fluid.amount > 0);
        if !swims {
            *event.result = SpawnCheck::Fail;
        }
    }
}

#[cfg(test)]
mod tests;
