//! 26.3 known-answer tests (what differs from 26.2: ids, the new cushion and poplar boats,
//! stepped position paths in relative moves and position syncs, the look-only packet's field
//! order, the `dye_color` metadata serializer, stepped interpolation of living entities), and
//! the real vanilla 26.3 capture (`ghast-protocol/tests/fixtures/capture_26_3.bin.zz`) through
//! the tracker.

mod common;

use std::io::Read as _;

use bytes::Bytes;
use common::W;
use ghast_entity::v26_3::{self, Tracker};
use ghast_entity::{Applied, Config, EntityClass, EntityType, MetaValue};
use ghast_protocol::codec::Reader;
use ghast_protocol::v26_3::play::clientbound::{ClientboundPlayPacket, id};
use ghast_protocol::{PacketSet, RawPacket};

const SELF: i32 = 1;

/// The 26.3 network id of an entity type, by name.
fn ty(name: &str) -> i32 {
    i32::from(ghast_data::v26_3::entity_by_name(name).unwrap().id)
}

fn login(dimension: &str) -> W {
    W::new()
        .i32(SELF)
        .bool(false)
        .varint(1)
        .str(dimension)
        .varint(20)
        .varint(12)
        .varint(12)
        .bool(false)
        .bool(true)
        .bool(false)
        .varint(0)
        .str(dimension)
        .i64(0)
        // game mode and previous game mode: VarInts since 26.3
        .varint(0)
        .varint(-1)
        .bool(false)
        .bool(false)
        .bool(false)
        .varint(0)
        .varint(63)
        // online mode, enforces secure chat
        .bool(false)
        .bool(false)
}

fn tracker(config: Config) -> Tracker {
    let mut t = Tracker::new(config);
    assert_eq!(
        t.apply(&login("minecraft:overworld").raw(id::LOGIN)),
        Ok(Applied::Changed)
    );
    for x in -4..=4 {
        for z in -4..=4 {
            t.apply(&W::new().i32(x).i32(z).raw(id::MAP_CHUNK)).unwrap();
        }
    }
    t
}

fn spawn(t: &mut Tracker, eid: i32, ty: i32, p: [f64; 3]) -> Applied {
    let w = W::new()
        .varint(eid)
        .uuid(0x1000 + eid as u128)
        .varint(ty)
        .f64(p[0])
        .f64(p[1])
        .f64(p[2])
        .u8(0) // zero LpVec3
        .i8(0)
        .i8(0)
        .i8(0)
        .varint(0);
    t.apply(&w.raw(id::SPAWN_ENTITY)).unwrap()
}

fn metadata(t: &mut Tracker, eid: i32, entries: W) {
    let w = W::new().varint(eid).bytes(&entries.raw(0).body).u8(0xFF);
    assert_eq!(t.apply(&w.raw(id::ENTITY_METADATA)), Ok(Applied::Changed));
}

/// A `move_entity_pos` body: linear (`steps` empty) or stepped (`(ticks, delta)` per step).
fn move_pos(eid: i32, on_ground: bool, linear: [i16; 3], steps: &[(i32, [i16; 3])]) -> W {
    let mut w = W::new()
        .varint(eid)
        .varint(i32::from(on_ground) | (steps.len() as i32) << 1);
    if steps.is_empty() {
        w = w.i16(linear[0]).i16(linear[1]).i16(linear[2]);
    }
    for (ticks, d) in steps {
        w = w.varint(*ticks).i16(d[0]).i16(d[1]).i16(d[2]);
    }
    w
}

#[test]
fn ids_come_from_the_26_3_registry() {
    assert_eq!(ty("player"), 159);
    let mut t = tracker(Config::default().with_player_list(false));
    assert_eq!(
        spawn(&mut t, 10, ty("player"), [0.5, 64.0, 0.5]),
        Applied::Changed
    );
    assert_eq!(t.get(10).unwrap().entity_type(), EntityType::Player);
    assert_eq!(t.get(10).unwrap().class(), EntityClass::Player);
    spawn(&mut t, 11, ty("item"), [0.5, 64.0, 0.5]);
    assert_eq!(t.get(11).unwrap().class(), EntityClass::Item);
    spawn(&mut t, 12, ty("experience_orb"), [0.5, 64.0, 0.5]);
    assert_eq!(t.get(12).unwrap().class(), EntityClass::ExperienceOrb);
    // New in 26.3: the cushion (1.0 x 0.25) and the poplar boats.
    spawn(&mut t, 13, ty("cushion"), [0.5, 64.0, 0.5]);
    let c = t.get(13).unwrap();
    assert_eq!(v26_3::info(c.entity_type()).unwrap().name, "cushion");
    assert_eq!(c.size(), Some((1.0, 0.25)));
    spawn(&mut t, 14, ty("poplar_boat"), [0.5, 64.0, 0.5]);
    spawn(&mut t, 15, ty("poplar_chest_boat"), [0.5, 64.0, 0.5]);
    assert_eq!(t.get(14).unwrap().class(), EntityClass::Object);
    assert_eq!(v26_3::SCALE_ATTRIBUTE, 30);
}

/// A linear move and a stepped one (`VecDelta`: chained deltas, the first relative to the
/// codec base): the base becomes the path's end; a zombie walks the queued steps (2 + 4 ticks)
/// and stands at the end afterwards.
#[test]
fn stepped_relative_moves_queue_their_steps() {
    let mut t = tracker(Config::default());
    spawn(&mut t, 10, ty("zombie"), [0.0, 64.0, 0.0]);
    t.tick();
    // Linear: +1 block x (4096 units).
    t.apply(&move_pos(10, true, [4096, 0, 0], &[]).raw(id::REL_ENTITY_MOVE))
        .unwrap();
    let e = t.get(10).unwrap();
    assert_eq!(v26_3::server_position(e), [1.0, 64.0, 0.0]);
    assert!(e.on_ground());
    for _ in 0..3 {
        t.tick();
    }
    assert_eq!(t.get(10).unwrap().position(), [1.0, 64.0, 0.0]);
    // Stepped: +0.5 y in 2 ticks, then +1 z in 4 ticks.
    let w = move_pos(10, false, [0; 3], &[(2, [0, 2048, 0]), (4, [0, 0, 4096])]);
    t.apply(&w.raw(id::REL_ENTITY_MOVE)).unwrap();
    let e = t.get(10).unwrap();
    assert_eq!(v26_3::server_position(e), [1.0, 64.5, 1.0]);
    assert_eq!(
        v26_3::interpolation_target(e).map(|t| t.0),
        Some([1.0, 64.5, 1.0])
    );
    assert!(!e.on_ground());
    t.tick();
    // currentStepTicks starts at 1: halfway up the first step.
    assert_eq!(t.get(10).unwrap().position(), [1.0, 64.25, 0.0]);
    t.tick();
    // Six ticks queued for an interpolation of 3: the pace speeds up (`interpolationSpeed`
    // 1 -> 4/3), so the second tick is already past the first step.
    let p = t.get(10).unwrap().position();
    assert_eq!(p[..2], [1.0, 64.5]);
    assert!(p[2] > 0.0 && p[2] < 0.1, "{p:?}");
    for _ in 0..4 {
        t.tick();
    }
    let e = t.get(10).unwrap();
    assert_eq!(e.position(), [1.0, 64.5, 1.0]);
    assert!(v26_3::interpolation_target(e).is_none());
    // A path with more steps than bytes is refused.
    let w = W::new()
        .varint(10)
        .varint(5 << 1)
        .varint(1)
        .i16(0)
        .i16(0)
        .i16(0);
    assert!(t.apply(&w.raw(id::REL_ENTITY_MOVE)).is_err());
}

/// Non-living entities only take a stepped path's end (`LinearInterpolationHandler` and plain
/// moves ignore the steps).
#[test]
fn non_living_entities_take_the_end_of_a_path() {
    let mut t = tracker(Config::default());
    spawn(&mut t, 11, ty("item"), [0.0, 64.0, 0.0]);
    let w = move_pos(11, true, [0; 3], &[(1, [4096, 0, 0]), (1, [4096, 0, 0])]);
    t.apply(&w.raw(id::REL_ENTITY_MOVE)).unwrap();
    assert_eq!(t.get(11).unwrap().position(), [2.0, 64.0, 0.0]);
    spawn(&mut t, 12, ty("oak_boat"), [0.0, 64.0, 0.0]);
    let w = move_pos(12, true, [0; 3], &[(5, [4096, 0, 0]), (5, [4096, 0, 0])]);
    t.apply(&w.raw(id::REL_ENTITY_MOVE)).unwrap();
    assert_eq!(
        v26_3::interpolation_target(t.get(12).unwrap()).map(|t| t.0),
        Some([2.0, 64.0, 0.0])
    );
    for _ in 0..3 {
        t.tick();
    }
    assert_eq!(t.get(12).unwrap().position(), [2.0, 64.0, 0.0]);
}

/// The look-only packet sends its on-ground flag before the angles.
#[test]
fn look_packet_has_on_ground_first() {
    let mut t = tracker(Config::default());
    spawn(&mut t, 11, ty("item"), [0.0, 64.0, 0.0]);
    let w = W::new().varint(11).bool(true).i8(64).i8(0);
    t.apply(&w.raw(id::ENTITY_LOOK)).unwrap();
    let e = t.get(11).unwrap();
    assert!(e.on_ground());
    assert_eq!(e.yaw(), 90.0);
}

/// `entity_position_sync` carries a `PositionPath` and no velocity: linear (one position) or
/// stepped (absolute positions with tick counts); an empty stepped path is refused.
#[test]
fn position_sync_reads_a_path() {
    let mut t = tracker(Config::default());
    spawn(&mut t, 11, ty("item"), [0.0, 64.0, 0.0]);
    let w = W::new()
        .varint(11)
        .varint(0)
        .f64(1.0)
        .f64(65.0)
        .f64(2.0)
        .f32(90.0)
        .f32(0.0)
        .bool(true);
    assert_eq!(
        t.apply(&w.raw(id::SYNC_ENTITY_POSITION)),
        Ok(Applied::Changed)
    );
    assert_eq!(t.get(11).unwrap().position(), [1.0, 65.0, 2.0]);
    spawn(&mut t, 10, ty("zombie"), [0.0, 64.0, 0.0]);
    let w = W::new()
        .varint(10)
        .varint(1)
        .varint(2)
        .f64(0.0)
        .f64(65.0)
        .f64(0.0)
        .varint(1)
        .f64(3.0)
        .f64(65.0)
        .f64(0.0)
        .varint(3)
        .f32(0.0)
        .f32(0.0)
        .bool(false);
    t.apply(&w.raw(id::SYNC_ENTITY_POSITION)).unwrap();
    let e = t.get(10).unwrap();
    assert_eq!(v26_3::server_position(e), [3.0, 65.0, 0.0]);
    t.tick();
    // The first step (1 tick) is reached at once.
    assert_eq!(t.get(10).unwrap().position(), [0.0, 65.0, 0.0]);
    for _ in 0..3 {
        t.tick();
    }
    assert_eq!(t.get(10).unwrap().position(), [3.0, 65.0, 0.0]);
    let w = W::new()
        .varint(10)
        .varint(1)
        .varint(0)
        .f32(0.0)
        .f32(0.0)
        .bool(false);
    assert!(t.apply(&w.raw(id::SYNC_ENTITY_POSITION)).is_err());
}

/// The `dye_color` serializer (id 43, a VarInt) is new in 26.3.
#[test]
fn dye_color_metadata() {
    let mut t = tracker(Config::default());
    spawn(&mut t, 13, ty("cushion"), [0.5, 64.0, 0.5]);
    // Index 8 is past the base entity's data; any index works for the parser.
    metadata(&mut t, 13, W::new().u8(8).varint(43).varint(14));
    let e = t.get(13).unwrap();
    assert_eq!(e.metadata().get(8), Some(&MetaValue::Enum(43, 14)));
}

const FIXTURE: &[u8] = include_bytes!("../../ghast-protocol/tests/fixtures/capture_26_3.bin.zz");

/// Every clientbound play packet of the real capture through the tracker (metadata on and off):
/// no errors, spawns at the packet coordinates with known types.
#[test]
fn real_capture_26_3() {
    let mut data = Vec::new();
    flate2::read::ZlibDecoder::new(FIXTURE)
        .read_to_end(&mut data)
        .unwrap();
    let data = Bytes::from(data);
    for config in [
        Config::default(),
        Config::default()
            .with_metadata(false)
            .with_player_list(false),
    ] {
        let mut t = Tracker::new(config);
        let mut r = Reader::new(&data);
        let (mut spawns, mut applied, mut moves) = (0, 0, 0);
        while r.remaining() > 0 {
            let state = r.read_u8().unwrap();
            let dir = r.read_u8().unwrap();
            let pid = r.read_varint().unwrap();
            let len = r.read_varint().unwrap() as usize;
            let body = r.read_bytes(len).unwrap();
            if state != 4 || dir != 0 {
                continue;
            }
            let raw = RawPacket::new(pid, body);
            let res = t.apply(&raw).unwrap_or_else(|e| panic!("{pid:#x}: {e:?}"));
            if res == Applied::Changed {
                applied += 1;
            }
            match ClientboundPlayPacket::decode_raw(&raw).unwrap() {
                ClientboundPlayPacket::SpawnEntity(p) if res == Applied::Changed => {
                    spawns += 1;
                    let e = t.get(p.entity_id).unwrap();
                    assert_eq!(v26_3::server_position(e), [p.x, p.y, p.z]);
                    assert!(v26_3::entity_type(e).is_some());
                }
                ClientboundPlayPacket::RelEntityMove(_)
                | ClientboundPlayPacket::EntityMoveLook(_)
                    if res == Applied::Changed =>
                {
                    moves += 1;
                }
                _ => {}
            }
            t.tick();
        }
        assert!(spawns > 0, "the capture has summons");
        assert!(applied > spawns);
        eprintln!(
            "{config:?}: {spawns} spawns, {moves} moves, {applied} changes, {} entities",
            t.len()
        );
    }
}

/// Random and truncated bodies for every packet the tracker wants never panic (errors are fine),
/// and ticking afterwards stays sound.
#[test]
fn garbage_never_panics() {
    let mut t = tracker(Config::default().with_skins(true));
    spawn(&mut t, 10, ty("zombie"), [0.5, 64.0, 0.5]);
    spawn(&mut t, 11, ty("item"), [0.5, 64.0, 0.5]);
    spawn(&mut t, 12, ty("cushion"), [0.5, 64.0, 0.5]);
    let ids: Vec<i32> = t
        .packet_ids()
        .filter(|&i| i != id::LOGIN && i != id::RESPAWN)
        .collect();
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for _ in 0..20_000 {
        let pid = ids[(next() % ids.len() as u64) as usize];
        let len = (next() % 48) as usize;
        let mut body: Vec<u8> = (0..len).map(|_| next() as u8).collect();
        if !body.is_empty() && next() % 2 == 0 {
            body[0] = [10u8, 11, 12][(next() % 3) as usize]; // aim at the tracked ids
        }
        let _ = t.apply_body(pid, &Bytes::from(body));
        if next() % 16 == 0 {
            t.tick();
        }
    }
    t.tick();
}

/// The death event (`entity_status` 3) sets the health to 0 (dead while the body stays),
/// with and without metadata tracking.
#[test]
fn death_event_ends_alive() {
    for config in [Config::default(), Config::default().with_metadata(false)] {
        let mut t = tracker(config);
        spawn(&mut t, 10, ty("zombie"), [0.0, 64.0, 0.0]);
        assert!(t.get(10).unwrap().is_alive());
        t.apply(&W::new().i32(10).i8(2).raw(id::ENTITY_STATUS))
            .unwrap();
        assert!(t.get(10).unwrap().is_alive());
        t.apply(&W::new().i32(10).i8(3).raw(id::ENTITY_STATUS))
            .unwrap();
        assert!(!t.get(10).unwrap().is_alive());
        assert!(!v26_3::alive(t.get(10).unwrap()));
    }
}
