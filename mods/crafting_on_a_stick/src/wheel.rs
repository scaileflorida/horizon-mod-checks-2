//! The selection wheel (`COASKeyMappings`, `COASWheelScreen`, `SBOpen`): a key opens the station
//! of a stick the player carries. Tapped, or with one stick, it opens the first; held, it shows
//! every stick on a wheel, and letting go of the key or clicking opens the one under the
//! pointer. A right click switches between the round layout and the list.
use super::config_file::{Folder, Shared};
use super::settings::{self, Layout};
use super::{ANVILS, CLIENT_FILE, ID, State, field, inventory_slots, transmute};
use mod_api::{
    ClientHost, EquipmentSlot, Flow, GuiVertex, Host, InputKeyEvent, ItemResource,
    ItemStack, KeyAction, KeyRegistration, PayloadCodec, PayloadId, Registrar,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent, ScreenRenderPostEvent,
    ServerHost, Tag, Text, ToServer, TooltipElement,
};
use std::sync::{Arc, Mutex, OnceLock};

/// The key's id within the mod.
const KEY: &str = "open_curios";

/// `SBOpen`: the stick the player picked, by its wheel item (every anvil is the anvil) and a
/// hash of its components, which tells two crafting tables with different grids apart.
#[derive(PayloadCodec)]
pub(crate) struct Pick {
    item: String,
    components: i64,
}

impl Pick {
    fn of(host: &dyn Host, shown: &ItemStack) -> Self {
        let nbt = shown.to_nbt(host).unwrap_or_default();
        Self {
            item: shown.item().id(host).to_string(),
            components: hash(field(&nbt, "components")),
        }
    }
}

/// FNV-1a over the components, with compound keys in order: both sides get the same number.
fn hash(components: Option<&Tag>) -> i64 {
    fn write(out: &mut String, tag: &Tag) {
        match tag {
            Tag::Compound(compound) => {
                let mut entries: Vec<_> = compound
                    .iter()
                    .map(|(key, value)| (key.to_string_lossy(), value))
                    .collect();
                entries.sort_by(|a, b| a.0.cmp(&b.0));
                out.push('{');
                for (key, value) in entries {
                    out.push_str(&format!("{key:?}:"));
                    write(out, value);
                    out.push(',');
                }
                out.push('}');
            }
            Tag::List(list) => {
                out.push('[');
                for value in list {
                    write(out, value);
                    out.push(',');
                }
                out.push(']');
            }
            value => out.push_str(&format!("{value:?}")),
        }
    }
    let mut text = String::new();
    // No components and an empty set of them are the same.
    if let Some(Tag::Compound(compound)) = components
        && compound.iter().next().is_some()
    {
        components.into_iter().for_each(|tag| write(&mut text, tag));
    }
    let hash = text.bytes().fold(0xCBF2_9CE4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    });
    hash as i64
}

/// `getWheelRepresentative`: every anvil shows as the anvil, the other sticks as themselves.
fn representative(state: &State, host: &dyn Host, stack: ItemStack) -> Option<ItemStack> {
    if ANVILS.contains(&state.path(stack.item())?) {
        transmute(host, &stack, state.key("anvil")?)
    } else {
        Some(stack)
    }
}

/// One option's area on the wheel, around its centre (`WheelPolygon`): its outline, which a
/// strip of quads fills from both ends, and where its item sits.
struct Area {
    points: Vec<[f32; 2]>,
    center: [f32; 2],
}

/// The wheel while it is up.
struct Up {
    /// Client ticks since it opened, for the fade (`openTick`).
    ticks: u32,
    /// The option under the pointer.
    selected: usize,
    picked: Option<ItemStack>,
    /// Where the pointer was: the selection follows it only when it moves.
    pointer: Option<[f32; 2]>,
}

/// The client half: the key, the wheel and the last pick.
#[derive(Default)]
pub(crate) struct Wheel {
    send: OnceLock<ToServer<Pick>>,
    up: Mutex<Option<Up>>,
    /// The last stick picked, first among the options next time (`lastSelection`).
    last: Mutex<Option<ItemStack>>,
    /// A left click on the wheel, acted on before the next frame (screen input hooks only read).
    clicked: Mutex<bool>,
}

impl Wheel {
    /// The key and both ends of the pick: the server opens the picked stick's station.
    pub(crate) fn register(&self, registrar: &mut dyn Registrar, state: Arc<State>) {
        registrar.register_key_mapping(
            KeyRegistration::new(KEY, "key.keyboard.v")
                .label("crafting_on_a_stick.key.open_curios")
                .category("key.category.minecraft.inventory"),
        );
        let mut payloads = registrar.payload_handlers();
        let mut view = payloads.registrar("1");
        let send = view.play_to_server_typed::<Pick>(
            PayloadId(format!("{ID}:sb_open")),
            move |pick, cx| {
                let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
                let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
                open_picked(&state, host, player, &pick);
                Ok(())
            },
        );
        let _ = self.send.set(send);
    }

    /// Before each frame: a click on the wheel picks.
    pub(crate) fn frame(&self, host: &mut dyn ClientHost) {
        if std::mem::take(&mut *self.clicked.lock().unwrap()) {
            self.pick(host);
        }
    }

    /// `ClientTickEvent.Pre`: the key opens the first stick or the wheel.
    pub(crate) fn tick(&self, state: &State, host: &mut dyn ClientHost) {
        if host.mod_screen() == Some(ID)
            && let Some(up) = self.up.lock().unwrap().as_mut()
        {
            up.ticks += 1;
        }
        if !host.consume_click(ID, KEY) || !host.playing() {
            return;
        }
        let options = self.options(state, host);
        let Some(first) = options.first() else {
            return;
        };
        if options.len() == 1 || !host.is_down(ID, KEY) {
            self.send(host, first);
            return;
        }
        *self.up.lock().unwrap() = Some(Up {
            ticks: 0,
            selected: 0,
            picked: Some(first.clone()),
            pointer: None,
        });
        host.mod_screen_open(ID);
    }

    /// The wheel's `keyReleased`: letting go of the key picks.
    pub(crate) fn key(&self, host: &mut dyn ClientHost, event: &InputKeyEvent<'_>) {
        if event.action != KeyAction::Release || host.mod_screen() != Some(ID) {
            return;
        }
        if host
            .mod_key(ID, KEY)
            .is_some_and(|(key, _)| key == event.key)
        {
            self.pick(host);
        }
    }

    /// A press on the wheel does nothing: the wheel acts on the release.
    pub(crate) fn press(
        &self,
        host: &dyn ClientHost,
        event: &ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(ID) && matches!(event.button, 0 | 1) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// The wheel's `mouseReleased`: left picks, right switches the layout and keeps it.
    pub(crate) fn release(
        &self,
        host: &dyn ClientHost,
        event: &ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        match event.button {
            0 => *self.clicked.lock().unwrap() = true,
            1 => {
                let layout = settings::wheel_layout().next();
                settings::set_wheel_layout(layout);
                save_layout(host, layout);
            }
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }

    /// `select`: the wheel closes and the stick under the pointer opens.
    fn pick(&self, host: &mut dyn ClientHost) {
        let up = self.up.lock().unwrap().take();
        host.mod_screen_close(ID);
        if let Some(item) = up.and_then(|up| up.picked) {
            *self.last.lock().unwrap() = Some(item.clone());
            self.send(host, &item);
        }
    }

    fn send(&self, host: &mut dyn ClientHost, shown: &ItemStack) {
        if let Some(send) = self.send.get() {
            let pick = Pick::of(host, shown);
            let _ = send.send(host, &pick);
        }
    }

    /// `getOptions`: the different sticks the player carries as the wheel shows them, in
    /// inventory order (main slots, armour, off hand), the last pick first.
    fn options(&self, state: &State, host: &dyn ClientHost) -> Vec<ItemStack> {
        let equipment = [
            EquipmentSlot::Feet,
            EquipmentSlot::Legs,
            EquipmentSlot::Chest,
            EquipmentSlot::Head,
            EquipmentSlot::OffHand,
        ];
        let carried = host.local_inventory().unwrap_or_default().into_iter();
        let mut options: Vec<ItemStack> = Vec::new();
        for shown in carried
            .chain(equipment.map(|slot| host.local_equipment(slot)))
            .flatten()
            .filter_map(|stack| representative(state, host, stack))
        {
            if options.iter().all(|o| !o.is_stackable_with(&shown)) {
                options.push(shown);
            }
        }
        if let Some(last) = self.last.lock().unwrap().as_ref()
            && let Some(at) = options.iter().position(|o| o.is_stackable_with(last))
        {
            options[..=at].rotate_right(1);
        }
        options
    }

    /// `render`: the dimmed screen, an area per option with its item, the one nearest the
    /// pointer lit, and its tooltip once the wheel has faded in.
    pub(crate) fn render(
        &self,
        state: &State,
        host: &dyn ClientHost,
        event: &mut ScreenRenderPostEvent<'_>,
    ) {
        if host.mod_screen() != Some(ID) {
            return;
        }
        let mut up = self.up.lock().unwrap();
        let Some(up) = up.as_mut() else {
            return;
        };
        let options = self.options(state, host);
        // `getAnimationT`: hidden for 4 ticks, then fading in over 6. What the game hands a screen
        // as `partialTick` is the frame's length in ticks.
        let t = ((up.ticks as f32 + event.draw.game_time_delta_ticks() - 4.0) / 6.0).clamp(0.0, 1.0);
        let [width, height] = event.draw.size();
        event
            .draw
            .fill([0.0, 0.0, width, height], with_alpha(0x4000_0000, t));
        let center = [width * 0.5, height * 0.5];
        if options.is_empty() {
            let text = host
                .translate("gui.crafting_on_a_stick.selection_wheel.no_tool")
                .unwrap_or_default();
            let at = [
                (center[0] - event.draw.text_width(&text) / 2.0).floor(),
                center[1].floor(),
            ];
            event.draw.text(&text, at, with_alpha(0xFFFF_FFFF, t), true);
            return;
        }
        let areas = layout(settings::wheel_layout(), options.len());
        // `mouseMoved`: the option with the point nearest the pointer.
        let pointer = event.screen.mouse;
        if up.pointer.is_some_and(|before| before != pointer) {
            up.selected = nearest(&areas, [pointer[0] - center[0], pointer[1] - center[1]]);
            up.picked = options.get(up.selected).cloned();
        }
        up.pointer = Some(pointer);
        let scale = ease(t);
        let at = |[x, y]: [f32; 2]| [center[0] + x * scale, center[1] + y * scale];
        for (i, (area, stack)) in areas.iter().zip(&options).enumerate() {
            let lit = up.selected == i;
            let base = if lit { 0xFFFF_FFFF } else { 0x80FF_FFFF };
            fill(&mut *event.draw, area, &at, with_alpha(base, t));
            let [x, y] = at(area.center);
            event
                .draw
                .item_stack(stack, [x - 8.0 * scale, y - 8.0 * scale], 16.0 * scale);
            if lit {
                fill(&mut *event.draw, area, &at, with_alpha(0x7FFF_FFFF, t));
            }
        }
        if t > 0.99
            && let Some(stack) = &up.picked
        {
            let lines: Vec<Text> = ItemResource::of(stack)
                .tooltip(host, host.gui_options().advanced_item_tooltips, false)
                .unwrap_or_default()
                .into_iter()
                .filter_map(|line| match line {
                    TooltipElement::Text(text, _) => Some(text),
                    _ => None,
                })
                .collect();
            let _ = event.draw.gui_tooltip(&lines, pointer);
        }
    }
}

/// Keeps the layout in the client config (`setWheelType`).
fn save_layout(host: &dyn ClientHost, layout: Layout) {
    let folder = Shared { mod_id: ID, files: host.config_files() };
    let text = folder
        .read(CLIENT_FILE)
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| settings::CLIENT_TEXT.to_owned());
    folder.write(CLIENT_FILE, settings::with_layout(&text, layout).as_bytes());
}

/// `SBOpen.handle`: the first stick in the player's inventory that shows as `pick` opens.
fn open_picked(state: &State, host: &mut dyn ServerHost, player: u128, pick: &Pick) {
    for slot in inventory_slots() {
        let place = mod_api::ItemPlace::PlayerSlot { player, slot };
        let Some(stack) = place.stack(host) else {
            continue;
        };
        let Some(shown) = representative(state, host, stack.clone()) else {
            continue;
        };
        let shown = Pick::of(host, &shown);
        if shown.item == pick.item && shown.components == pick.components {
            state.ask(player, place, stack.item());
            return;
        }
    }
}

/// The area with the outline point nearest `at`; the first of equals.
fn nearest(areas: &[Area], at: [f32; 2]) -> usize {
    let mut best = (f32::INFINITY, 0);
    for (i, area) in areas.iter().enumerate() {
        for [x, y] in &area.points {
            let distance = (x - at[0]).powi(2) + (y - at[1]).powi(2);
            if distance < best.0 {
                best = (distance, i);
            }
        }
    }
    best.1
}

/// `WheelPolygon.fill`: the outline as a strip of quads, each taking two points from either end.
fn fill(
    draw: &mut dyn mod_api::DrawContext,
    area: &Area,
    at: &dyn Fn([f32; 2]) -> [f32; 2],
    argb: u32,
) {
    let vertex = |point| GuiVertex {
        pos: at(point),
        argb,
    };
    let p = &area.points;
    let n = p.len();
    let mut triangles = Vec::with_capacity(n);
    let mut i = 0;
    while 2 * i + 4 <= n {
        let [a, b, c, d] = [p[i], p[i + 1], p[n - i - 2], p[n - i - 1]].map(vertex);
        triangles.push([a, b, c]);
        triangles.push([a, c, d]);
        i += 1;
    }
    draw.triangles(&triangles);
}

/// `applyAlpha`: the colour's alpha scaled by `t`.
fn with_alpha(argb: u32, t: f32) -> u32 {
    let alpha = (((argb >> 24) as f32 * t) as u32) & 0xFF;
    (alpha << 24) | (argb & 0x00FF_FFFF)
}

/// `easeScale`: an ease-out that overshoots a little before it settles at 1.
fn ease(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

fn layout(layout: Layout, options: usize) -> Vec<Area> {
    match layout {
        Layout::Round => round(options),
        Layout::List => list(options),
    }
}

/// `RoundWheelLayout`: the first option in a disc at the centre, the others in a ring around
/// it, clockwise from the top, with a gap between them.
fn round(options: usize) -> Vec<Area> {
    const GAP: f32 = 2.0;
    const R1: f32 = 32.0;
    const R3: f32 = 64.0;
    const R0: f32 = R1 - 2.0 * GAP;
    const R2: f32 = (R1 + R3) / 2.0;
    const CENTRAL: usize = 360;
    const HALF_AROUND: usize = 360;
    let point = |ratio: f32, distance: f32| {
        let rad = std::f32::consts::TAU * ratio;
        [distance * rad.sin(), -distance * rad.cos()]
    };
    if options == 0 {
        return Vec::new();
    }
    let around = options - 1;
    let mut areas = vec![Area {
        points: (0..CENTRAL)
            .map(|i| point(-(i as f32) / CENTRAL as f32, R0))
            .collect(),
        center: [0.0, 0.0],
    }];
    for index in 0..around {
        let gap = |r: f32| match around {
            1 => 0.0,
            _ => (GAP / r).asin() / std::f32::consts::TAU,
        };
        let (gap1, gap3) = (gap(R1), gap(R3));
        let n = around as f32;
        let (alpha1, beta1) = (
            (index as f32 - 0.5) / n + gap1,
            (index as f32 + 0.5) / n - gap1,
        );
        let (alpha3, beta3) = (
            (index as f32 - 0.5) / n + gap3,
            (index as f32 + 0.5) / n - gap3,
        );
        let mut points = vec![[0.0; 2]; HALF_AROUND * 2];
        for j in 0..HALF_AROUND {
            let t = j as f32 / (HALF_AROUND - 1) as f32;
            points[j] = point(alpha1 + (beta1 - alpha1) * t, R1);
            points[HALF_AROUND * 2 - j - 1] = point(alpha3 + (beta3 - alpha3) * t, R3);
        }
        areas.push(Area {
            points,
            center: point(index as f32 / n, R2),
        });
    }
    areas
}

/// `ListWheelLayout`: a row of squares, the first in the middle, the others to its left and
/// right.
fn list(options: usize) -> Vec<Area> {
    const RADIUS: f32 = 9.0;
    const SPACING: f32 = 4.0;
    if options == 0 {
        return Vec::new();
    }
    let around = options as i32 - 1;
    let left = around - around / 2;
    (0..options as i32)
        .map(|i| {
            let order = match i {
                0 => 0,
                i if i < left + 1 => i - left - 1,
                i => i - left,
            };
            let x = order as f32 * (SPACING + RADIUS * 2.0);
            Area {
                points: vec![
                    [x - RADIUS, -RADIUS],
                    [x - RADIUS, RADIUS],
                    [x + RADIUS, RADIUS],
                    [x + RADIUS, -RADIUS],
                ],
                center: [x, 0.0],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compound(entries: &[(&str, Tag)]) -> Tag {
        let mut compound = mod_api::Compound::new();
        for (key, value) in entries {
            compound.insert((*key).into(), value.clone());
        }
        Tag::Compound(compound)
    }

    #[test]
    fn the_hash_ignores_key_order_and_sees_every_value() {
        let (one, two) = (Tag::Int(1), Tag::Int(2));
        let a = compound(&[("x", one.clone()), ("y", two.clone())]);
        let b = compound(&[("y", two.clone()), ("x", one.clone())]);
        let c = compound(&[("x", two), ("y", one)]);
        assert_eq!(hash(Some(&a)), hash(Some(&b)));
        assert_ne!(hash(Some(&a)), hash(Some(&c)));
        assert_eq!(hash(None), hash(Some(&compound(&[]))));
        assert_ne!(hash(None), hash(Some(&a)));
    }

    #[test]
    fn the_round_wheel_puts_the_first_in_the_middle_and_the_rest_clockwise_from_the_top() {
        let areas = round(5);
        assert_eq!(areas.len(), 5);
        assert_eq!(nearest(&areas, [0.0, 0.0]), 0);
        assert_eq!(nearest(&areas, [0.0, -60.0]), 1);
        assert_eq!(nearest(&areas, [60.0, 0.0]), 2);
        assert_eq!(nearest(&areas, [0.0, 60.0]), 3);
        assert_eq!(nearest(&areas, [-60.0, 0.0]), 4);
    }

    #[test]
    fn the_list_spreads_from_the_middle_with_the_extra_one_on_the_left() {
        let centers: Vec<f32> = list(4).iter().map(|area| area.center[0]).collect();
        assert_eq!(centers, [0.0, -44.0, -22.0, 22.0]);
        assert_eq!(nearest(&list(4), [-30.0, 0.0]), 2);
    }

    #[test]
    fn every_number_of_sticks_has_a_layout() {
        for options in 0..40 {
            assert_eq!(round(options).len(), options);
            assert_eq!(list(options).len(), options);
            let points = round(options).into_iter().flat_map(|area| area.points);
            assert!(points.flatten().all(f32::is_finite));
        }
    }

    #[test]
    fn the_wheel_grows_past_its_size_and_settles() {
        assert!(ease(0.0).abs() < 1e-5);
        assert!(ease(0.7) > 1.0);
        assert_eq!(ease(1.0), 1.0);
        assert_eq!(with_alpha(0x8011_2233, 0.5), 0x4011_2233);
    }
}
