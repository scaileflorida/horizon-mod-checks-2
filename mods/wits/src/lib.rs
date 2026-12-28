//! WITS (What is this structure?) for Horizon.
//!
//! `/wits` lists the structures whose start's box holds the block the player stands in, and
//! `/witsop <dimension> <location>` the ones at any position, for operators.
use mod_api::text::{TextClick, TextStyle};
use mod_api::{
    ChunkLoadEvent, ChunkUnloadEvent, Command, CommandArgumentValue, Flow, Hooks,
    RegisterCommandsEvent, RunModCommandEvent, ServerHost, Text, TextHover, WorldLifecycleEvent,
};

pub mod kept;
pub mod search;

#[derive(Default)]
pub struct Wits;

fn color(name: &str) -> TextStyle {
    let mut style = TextStyle::default();
    style.color = Some(name.to_owned());
    style
}

/// `ComponentUtils.copyOnClickText` in gold: the brackets are gold and the name keeps its green.
fn copy_on_click(name: &str) -> Text {
    let mut style = color("green");
    style.click = Some(TextClick::CopyToClipboard(name.to_owned()));
    style.hover = Some(TextHover::Text(Box::new(Text::translate(
        "chat.copy.click",
        Vec::new(),
    ))));
    style.insertion = Some(name.to_owned());
    Text::translate(
        "chat.square_brackets",
        vec![Text::literal(name).with_style(style)],
    )
    .with_style(color("gold"))
}

/// The command's answer. `spot` is the position `/witsop` was given, None for `/wits`.
pub fn answer(structures: &[String], spot: Option<[i32; 3]>) -> Text {
    if structures.is_empty() {
        return Text::literal(match spot {
            None => "There's no structures at your location.",
            Some(_) => "There's no structures at the location.",
        });
    }
    let mut line = match spot {
        None => Text::literal("Structure(s) at your location:"),
        Some(pos) => Text::literal("Structure(s) at ")
            .append(Text::translate(
                "chat.coordinates",
                pos.map(|c| Text::literal(c.to_string())).to_vec(),
            ))
            .append(Text::literal(":")),
    };
    for name in structures {
        line = line
            .append(Text::literal("\n -"))
            .append(copy_on_click(name));
    }
    line
}

#[mod_api::horizon_mod]
impl Hooks for Wits {
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend([
            Command::new("wits"),
            Command::op("witsop <dimension:dimension> <location:vec3>", 2),
        ]);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let command = event.command;
        let player = command.player();
        let (level, pos, spot) = match command.literals.first().map(String::as_str) {
            Some("wits") => {
                let Some(level) = command.dimension.id(host).and_then(|id| host.level(&id)) else {
                    return Flow::Continue;
                };
                // Where the player stands, even when the command runs elsewhere.
                let stands = || player.and_then(|player| player.entity().block_position(host));
                (level, stands().unwrap_or([0, 0, 0]), None)
            }
            Some("witsop") => {
                let (
                    Some(CommandArgumentValue::Dimension(level)),
                    Some(CommandArgumentValue::Vec3(location)),
                ) = (command.argument("dimension"), command.argument("location"))
                else {
                    return Flow::Continue;
                };
                let pos = location.map(|c| c.floor() as i32);
                (*level, pos, Some(pos))
            }
            _ => return Flow::Continue,
        };
        let Some(structures) = search::structures_at(host, level, pos) else {
            // Past the edge of the world, where Java breaks. `mixins/answers.rs` does that before it gets here.
            let _ = host.mod_command_fail(Text::translate("command.failed", Vec::new()));
            return Flow::Cancel;
        };
        let line = answer(&structures, spot);
        // Answers to the console and command blocks also go to the operators.
        let _ = if player.is_some() {
            host.commands().feedback(line)
        } else {
            host.commands().feedback_broadcast(line)
        };
        Flow::Cancel
    }

    fn chunk_load(&self, _: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
        kept::came(event.dimension, event.chunk, event.new);
    }

    fn chunk_unload(&self, _: &mut dyn ServerHost, event: &mut ChunkUnloadEvent<'_>) {
        kept::went(event.dimension, event.chunk);
    }

    fn world_lifecycle(&self, _: &mut dyn ServerHost, _: &mut WorldLifecycleEvent<'_>) {
        kept::closed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Horizon refuses a mod for the server alone that needs something on the client.
    #[test]
    fn players_do_not_need_the_mod() {
        let mods = [mod_api::ModEntry::new("wits", Box::new(Wits))];
        let needs = mod_api::testing::with_mods(mods.into(), || {
            assert_eq!(mod_api::__private::mods().len(), 1);
            mod_api::__private::client_requirement("wits")
        });
        assert_eq!(needs, None);
    }

    #[test]
    fn a_spot_without_structures_says_so() {
        assert_eq!(
            answer(&[], None),
            Text::literal("There's no structures at your location.")
        );
        assert_eq!(
            answer(&[], Some([1, 2, 3])),
            Text::literal("There's no structures at the location.")
        );
    }

    #[test]
    fn every_start_gets_its_own_line() {
        let shaft = "minecraft:mineshaft".to_owned();
        let line = |text: Text| {
            text.append(Text::literal("\n -"))
                .append(copy_on_click(&shaft))
        };
        assert_eq!(
            answer(&[shaft.clone(), shaft.clone()], None),
            line(line(Text::literal("Structure(s) at your location:")))
        );
    }

    #[test]
    fn witsop_names_the_position() {
        let heading = Text::literal("Structure(s) at ")
            .append(Text::translate(
                "chat.coordinates",
                ["-5", "64", "12"].map(Text::literal).to_vec(),
            ))
            .append(Text::literal(":"));
        let id = "minecraft:igloo".to_owned();
        assert_eq!(
            answer(std::slice::from_ref(&id), Some([-5, 64, 12])),
            heading
                .append(Text::literal("\n -"))
                .append(copy_on_click(&id))
        );
    }
}
