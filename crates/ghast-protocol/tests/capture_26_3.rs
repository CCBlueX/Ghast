//! Decodes real bytes captured from a vanilla 26.3 server (protocol 777): an offline
//! login, the configuration state and 100 s of play on a flat world, recorded by
//! `examples/login_26_3.rs` (see there for the record format) while the server console ran
//! `tests/fixtures/capture_26_3_console.sh`: items with many data components (the new 26.3
//! ones among them), signs, entities that walk or ride rails, a falling block, particles,
//! an explosion, teams, a boss bar, advancements, post effects, swings, game-mode changes
//! and a death with respawn.
//!
//! Every packet must decode strictly (no trailing bytes) with the generated types and
//! re-encode to the identical bytes; chunk sections must parse completely.
//!
//! The capture also exercises what changed from 776 to 777 (`codegen/protocol/delta/777.json`);
//! [`Delta`] lists each item and what real bytes must show of it.

#![cfg(feature = "v26_3")]

use std::collections::BTreeMap;
use std::io::Read;

use bytes::Bytes;
use ghast_protocol::codec::Reader;
use ghast_protocol::types::chunk::{Palette, Sections};
use ghast_protocol::v26_3::{configuration, handshaking, login, play, status};
use ghast_protocol::{PacketSet, RawPacket};

const FIXTURE: &[u8] = include_bytes!("fixtures/capture_26_3.bin.zz");

struct Record {
    state: u8,
    dir: u8,
    raw: RawPacket,
}

fn records() -> Vec<Record> {
    let mut data = Vec::new();
    flate2::read::ZlibDecoder::new(FIXTURE)
        .read_to_end(&mut data)
        .unwrap();
    let data = Bytes::from(data);
    let mut r = Reader::new(&data);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let state = r.read_u8().unwrap();
        let dir = r.read_u8().unwrap();
        let id = r.read_varint().unwrap();
        let len = r.read_varint().unwrap() as usize;
        let body = r.read_bytes(len).unwrap();
        out.push(Record {
            state,
            dir,
            raw: RawPacket::new(id, body),
        });
    }
    out
}

/// Strict decode, then re-encode and compare bytes; returns the packet name.
fn check<S: PacketSet + std::fmt::Debug>(raw: &RawPacket) -> (&'static str, S) {
    let p = S::decode_raw(raw).unwrap_or_else(|e| {
        panic!(
            "{:?} {:#04x} ({:?}): {e}\n{:02x?}",
            S::STATE,
            raw.id,
            S::name_of(raw.id),
            &raw.body[..raw.body.len().min(128)]
        )
    });
    let mut w = bytes::BytesMut::new();
    p.encode_body(&mut w).unwrap();
    assert_eq!(
        &w[..],
        &raw.body[..],
        "re-encoding {} changed the bytes",
        p.name()
    );
    (p.name(), p)
}

#[test]
fn every_captured_packet_decodes_and_reencodes() {
    let recs = records();
    assert!(recs.len() > 50, "fixture too small: {}", recs.len());
    let mut counts: BTreeMap<(u8, u8, &'static str), usize> = BTreeMap::new();
    let mut chunks = 0;
    let mut sections = 0;
    let mut components = 0;
    let mut delta = Delta::default();
    let mut bytes: BTreeMap<&'static str, usize> = BTreeMap::new();
    for rec in &recs {
        let name = match (rec.state, rec.dir) {
            (0, 1) => check::<handshaking::serverbound::ServerboundHandshakingPacket>(&rec.raw).0,
            (1, 0) => check::<status::clientbound::ClientboundStatusPacket>(&rec.raw).0,
            (1, 1) => check::<status::serverbound::ServerboundStatusPacket>(&rec.raw).0,
            (2, 0) => {
                let (n, p) = check::<login::clientbound::ClientboundLoginPacket>(&rec.raw);
                let _ = p;
                n
            }
            (2, 1) => check::<login::serverbound::ServerboundLoginPacket>(&rec.raw).0,
            (3, 0) => {
                let (n, p) =
                    check::<configuration::clientbound::ClientboundConfigurationPacket>(&rec.raw);
                delta.see_configuration(&p);
                n
            }
            (3, 1) => {
                check::<configuration::serverbound::ServerboundConfigurationPacket>(&rec.raw).0
            }
            (4, 0) => {
                let (n, p) = check::<play::clientbound::ClientboundPlayPacket>(&rec.raw);
                delta.see(&p);
                if let play::clientbound::ClientboundPlayPacket::SetSlot(s) = &p
                    && let Some(body) = &s.item.body
                {
                    assert_eq!(body.components.len() as i32, body.added_component_count);
                    components += body.components.len();
                }
                *bytes.entry(n).or_default() += rec.raw.body.len();
                if let play::clientbound::ClientboundPlayPacket::MapChunk(c) = p {
                    chunks += 1;
                    let mut nonempty = 0;
                    for s in Sections::new(&c.chunk_data) {
                        let s = s.unwrap_or_else(|e| panic!("chunk {} {}: {e}", c.x, c.z));
                        sections += 1;
                        if s.block_count > 0 {
                            nonempty += 1;
                            // Every non-empty flat-world section has real block ids.
                            assert!(!matches!(s.blocks.palette, Palette::Single(0)));
                        }
                        for i in [0, 4095] {
                            assert!(s.blocks.get(i).is_some());
                        }
                    }
                    assert!(nonempty >= 1, "flat chunk without blocks");
                }
                n
            }
            (4, 1) => {
                let (n, p) = check::<play::serverbound::ServerboundPlayPacket>(&rec.raw);
                delta.see_serverbound(&p);
                n
            }
            other => panic!("bad record {other:?}"),
        };
        *counts.entry((rec.state, rec.dir, name)).or_default() += 1;
    }
    for ((s, d, n), c) in &counts {
        let b = if (*s, *d) == (4, 0) {
            bytes.get(n).copied().unwrap_or(0)
        } else {
            0
        };
        eprintln!("{s} {d} {n}: {c} ({b} bytes)");
    }
    let has = |s: u8, d: u8, n: &str| counts.keys().any(|k| k.0 == s && k.1 == d && k.2 == n);
    for (s, d, n) in [
        (2, 0, "success"),
        (3, 0, "select_known_packs"),
        (3, 0, "registry_data"),
        (3, 0, "tags"),
        (3, 0, "finish_configuration"),
        (4, 0, "login"),
        (4, 0, "position"),
        (4, 0, "chunk_batch_start"),
        (4, 0, "chunk_batch_finished"),
        (4, 1, "teleport_confirm"),
        (4, 0, "set_slot"),
        (4, 0, "multi_block_change"),
        (4, 0, "block_change"),
        (4, 0, "teams"),
        (4, 0, "boss_bar"),
        (4, 0, "system_chat"),
        (4, 0, "keep_alive"),
        (4, 1, "keep_alive"),
    ] {
        assert!(has(s, d, n), "fixture has no {n}");
    }
    assert!(
        chunks > 0 && sections >= chunks * 16,
        "{chunks} chunks, {sections} sections"
    );
    assert!(components >= 8, "only {components} item components decoded");
    delta.assert_complete();
    // Coverage: which packet types of each set the real bytes contain (the rest are checked
    // by the round-trip tests and the delta's per-op evidence only).
    type Set = (u8, u8, &'static [i32], fn(i32) -> Option<&'static str>);
    let sets: [Set; 9] = [
        (
            0,
            1,
            handshaking::serverbound::ServerboundHandshakingPacket::IDS,
            handshaking::serverbound::ServerboundHandshakingPacket::name_of,
        ),
        (
            1,
            0,
            status::clientbound::ClientboundStatusPacket::IDS,
            status::clientbound::ClientboundStatusPacket::name_of,
        ),
        (
            1,
            1,
            status::serverbound::ServerboundStatusPacket::IDS,
            status::serverbound::ServerboundStatusPacket::name_of,
        ),
        (
            2,
            0,
            login::clientbound::ClientboundLoginPacket::IDS,
            login::clientbound::ClientboundLoginPacket::name_of,
        ),
        (
            2,
            1,
            login::serverbound::ServerboundLoginPacket::IDS,
            login::serverbound::ServerboundLoginPacket::name_of,
        ),
        (
            3,
            0,
            configuration::clientbound::ClientboundConfigurationPacket::IDS,
            configuration::clientbound::ClientboundConfigurationPacket::name_of,
        ),
        (
            3,
            1,
            configuration::serverbound::ServerboundConfigurationPacket::IDS,
            configuration::serverbound::ServerboundConfigurationPacket::name_of,
        ),
        (
            4,
            0,
            play::clientbound::ClientboundPlayPacket::IDS,
            play::clientbound::ClientboundPlayPacket::name_of,
        ),
        (
            4,
            1,
            play::serverbound::ServerboundPlayPacket::IDS,
            play::serverbound::ServerboundPlayPacket::name_of,
        ),
    ];
    let (mut seen, mut total) = (0, 0);
    for (st, d, ids, name_of) in sets {
        let missing: Vec<&str> = ids
            .iter()
            .filter_map(|&i| name_of(i))
            .filter(|n| !has(st, d, n))
            .collect();
        total += ids.len();
        seen += ids.len() - missing.len();
        eprintln!("never in real bytes ({st} {d}): {}", missing.join(" "));
    }
    eprintln!("packet types in real bytes: {seen} of {total}");
}

/// What the capture shows of the 776 -> 777 changes. Each flag is one item of the delta
/// that real bytes exercised; `NOT_IN_CAPTURE` names the items they do not.
#[derive(Default, Debug)]
struct Delta {
    /// Configuration: the three registries synced since 777.
    registry_decorated_pot_pattern: bool,
    registry_block_transformer: bool,
    registry_block_state_provider: bool,
    /// Play login / respawn spawn info: VarInt game mode, optional previous game mode
    /// (none and some).
    spawn_previous_none: bool,
    spawn_previous_some: bool,
    /// The new clientbound play packets.
    add_transient_block: bool,
    post_effects: bool,
    swing_animation: bool,
    /// Entity position sync with a linear path; relative moves with a linear and a stepped
    /// path; look-only moves.
    sync_linear: bool,
    move_linear: bool,
    move_stepped: bool,
    move_look_stepped: bool,
    look: bool,
    /// Particles in the new field order (a new 26.3 particle type among them).
    particles: bool,
    particle_poplar: bool,
    /// Explosion with the trailing `playSound`.
    explosion_sound: bool,
    /// Sign editor side as a VarInt.
    sign_editor_front: bool,
    /// Advancements with a display (x / y after each entry).
    advancement_display: bool,
    /// Byte-array light masks in chunk data.
    chunk_light_masks: bool,
    /// Every new component type in a received item stack.
    components: std::collections::BTreeSet<i32>,
    removed_component: bool,
    resolvable_const: bool,
    resolvable_ref: bool,
    resolvable_float_const: bool,
    resolvable_float_ref: bool,
    mob_visibility_tag: bool,
    mob_visibility_ids: bool,
    pot_decorations: bool,
    instrument_inline: bool,
    trim_inline: bool,
    teleport_randomly: bool,
    sign_text_filtered: bool,
    /// Entity data with the new `dye_color` serializer (a cushion's colour).
    metadata_dye_color: bool,
    /// The serverbound packets the example sends in their 777 form.
    teleport_confirm: bool,
    punch: bool,
    update_sign: bool,
}

/// Delta items the capture does not exercise (checked by the round-trip tests and the
/// per-op evidence in `delta/777.json` only).
#[allow(dead_code)]
const NOT_IN_CAPTURE: &[&str] = &[
    "configuration post_effects (sent only when a player with post effects is reconfigured)",
    "update_light (block light changes in loaded chunks)",
    "player_chat partial filter mask (needs chat filtering)",
    "sync_entity_position with a stepped path",
    "debug packets",
];

const NEW_COMPONENTS: &[&str] = &[
    "attack_animation",
    "interact_animation",
    "block_transformer",
    "villager_food",
    "compostable",
    "cooking_fuel",
    "brewing_fuel",
    "mob_visibility",
    "provides_pottery_pattern",
    "sign_text_front",
    "sign_text_back",
    "waxed",
    "cushion/color",
];

impl Delta {
    fn see_configuration(
        &mut self,
        p: &configuration::clientbound::ClientboundConfigurationPacket,
    ) {
        use configuration::clientbound::ClientboundConfigurationPacket as C;
        if let C::RegistryData(r) = p {
            match r.id.as_ref() as &str {
                "minecraft:decorated_pot_pattern" => self.registry_decorated_pot_pattern = true,
                "minecraft:block_transformer" => self.registry_block_transformer = true,
                "minecraft:worldgen/block_state_provider" => {
                    self.registry_block_state_provider = true
                }
                _ => {}
            }
        }
    }

    fn see_serverbound(&mut self, p: &play::serverbound::ServerboundPlayPacket) {
        use play::serverbound::ServerboundPlayPacket as S;
        match p {
            S::TeleportConfirm(t) => self.teleport_confirm |= t.y != 0.0,
            S::Punch(_) => self.punch = true,
            S::UpdateSign(u) => {
                self.update_sign |= u.side.0 == 1 && u.text1.as_ref() as &str == "ghast"
            }
            _ => {}
        }
    }

    fn slot(&mut self, s: &ghast_protocol::defs::p777::types::Slot) {
        use ghast_protocol::defs::p777::types::{
            ResolvableFloatValue as F, ResolvableIntValue as I, SlotComponentData as D,
        };
        use ghast_protocol::types::{Holder, HolderSet};
        let Some(b) = &s.body else { return };
        self.removed_component |= !b.remove_components.is_empty();
        let mut int = |v: &ghast_protocol::defs::p777::types::ResolvableInt| match &v.value {
            I::True(_) => self.resolvable_const = true,
            I::False(_) => self.resolvable_ref = true,
            _ => {}
        };
        let mut floats = Vec::new();
        for c in &b.components {
            match &c.data {
                D::Compostable(v) => int(v),
                D::CookingFuel(f) => {
                    int(&f.burn_time);
                    floats.push(f.speed_multiplier.value.clone());
                }
                D::BrewingFuel(f) => {
                    int(&f.uses);
                    floats.push(f.speed_multiplier.value.clone());
                }
                _ => {}
            }
        }
        for f in floats {
            match f {
                F::True(_) => self.resolvable_float_const = true,
                F::False(_) => self.resolvable_float_ref = true,
                _ => {}
            }
        }
        for c in &b.components {
            self.components.insert(c.r#type.0);
            match &c.data {
                D::MobVisibility(m) => match &m.targeting_entity_types {
                    HolderSet::Tag(_) => self.mob_visibility_tag = true,
                    HolderSet::Ids(_) => self.mob_visibility_ids = true,
                },
                D::PotDecorations(p) => {
                    self.pot_decorations |= p.back.is_some()
                        && p.left.is_some()
                        && p.right.is_none()
                        && p.front.is_some();
                }
                D::Instrument(Holder::Inline(i)) => {
                    self.instrument_inline |= i.durability_damage == 3
                }
                D::Trim(t) => {
                    if let Holder::Inline(m) = &t.material {
                        self.trim_inline |= m.palette_id.as_ref() as &str == "minecraft:gold";
                    }
                }
                D::Consumable(c) => {
                    for e in &c.effects {
                        if let ghast_protocol::defs::p777::types::ItemConsumeEffectBody::TeleportRandomly(t) = &e.body {
                            self.teleport_randomly |= t.diameter == 8.0 && !t.directional_particles;
                        }
                    }
                }
                D::SignTextBack(t) => self.sign_text_filtered |= t.filtered_messages.is_some(),
                _ => {}
            }
        }
    }

    fn see(&mut self, p: &play::clientbound::ClientboundPlayPacket) {
        use ghast_protocol::types::MovePath;
        use play::clientbound::ClientboundPlayPacket as P;
        match p {
            P::Login(l) => {
                self.spawn_previous_none |= l.world_state.previous_gamemode == 0;
            }
            P::Respawn(r) => {
                self.spawn_previous_some |= r.world_state.previous_gamemode != 0;
            }
            // The falling sand / gravel lands on the flat floor (y -61 or the stone above it).
            P::AddTransientBlock(t) => {
                assert!((-62..=-55).contains(&t.location.y), "{t:?}");
                self.add_transient_block |= t.block_state != 0;
            }
            P::PostEffects(e) => {
                self.post_effects |= e
                    .effects
                    .iter()
                    .any(|s| s.as_ref() as &str == "minecraft:creeper")
            }
            P::SwingAnimation(_) => self.swing_animation = true,
            P::SyncEntityPosition(s) => {
                use play::clientbound::SyncEntityPositionPathData as D;
                // Field order check beyond the length: every synced entity is near the floor.
                match &s.path.data {
                    D::Linear(p) => {
                        assert!((-70.0..-50.0).contains(&p.y), "{s:?}");
                        assert!((-90.0..=90.0).contains(&s.pitch), "{s:?}");
                        self.sync_linear = true;
                    }
                    D::Stepped(steps) => {
                        for p in steps {
                            assert!((-70.0..-50.0).contains(&p.position.y), "{s:?}");
                        }
                    }
                    _ => {}
                }
            }
            P::RelEntityMove(m) => match &m.delta.path {
                MovePath::Linear(_) => self.move_linear = true,
                MovePath::Stepped(s) => {
                    assert!(s.iter().all(|st| st.ticks >= 0), "{m:?}");
                    self.move_stepped |= !s.is_empty();
                }
            },
            P::EntityMoveLook(m) => {
                if let MovePath::Stepped(_) = &m.delta.path {
                    self.move_look_stepped = true;
                }
            }
            P::EntityLook(_) => self.look = true,
            P::WorldParticles(w) => {
                // The console's particles are all at y -59 / -58 with at most 50 of them.
                assert!(
                    (-60.0..-57.0).contains(&w.y) && (0..=50).contains(&w.amount),
                    "{w:?}"
                );
                self.particles |= w.amount > 0;
                self.particle_poplar |= w.particle.r#type
                    == ghast_protocol::defs::p777::types::ParticleType::ORANGE_POPLAR_LEAVES;
            }
            // The TNT was summoned at (14, -60, 7).
            P::Explosion(e) => {
                assert!(
                    (e.center.x - 14.0).abs() < 1.5 && (e.center.z - 7.0).abs() < 1.5,
                    "{e:?}"
                );
                self.explosion_sound |= e.play_sound;
            }
            P::OpenSignEntity(o) => self.sign_editor_front |= o.side.0 == 1,
            P::Advancements(a) => {
                self.advancement_display |= a
                    .advancement_mapping
                    .iter()
                    .any(|m| m.value.display_data.is_some());
            }
            P::MapChunk(c) => {
                self.chunk_light_masks |= !c.sky_light_mask.is_empty();
            }
            P::SetSlot(s) => self.slot(&s.item),
            P::WindowItems(w) => {
                for s in &w.items {
                    self.slot(s);
                }
            }
            P::EntityMetadata(m) => {
                let dbg = format!("{:?}", m.metadata);
                self.metadata_dye_color |= dbg.contains("DyeColor(");
            }
            _ => {}
        }
    }

    fn assert_complete(&self) {
        use ghast_protocol::defs::p777::types::SlotComponentType;
        let missing: Vec<&str> = NEW_COMPONENTS
            .iter()
            .copied()
            .filter(|n| {
                !self
                    .components
                    .iter()
                    .any(|&t| SlotComponentType::new(t).name() == Some(n))
            })
            .collect();
        let flags = format!("{self:?}");
        let off: Vec<&str> = flags
            .split(", ")
            .filter(|f| f.ends_with(": false"))
            .collect();
        assert!(
            missing.is_empty() && off.is_empty(),
            "new components not in real bytes: {missing:?}; delta items not seen: {off:?}"
        );
    }
}
