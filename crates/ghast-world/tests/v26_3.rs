//! 26.3 world against real server bytes, two captures of a local vanilla 26.3 server (offline
//! throwaway players):
//!
//! - `../../ghast-protocol/tests/fixtures/capture_26_3.bin.zz`, the protocol crate's capture
//!   (flat world; items, entities, falling blocks — which send the new `add_transient_block` —,
//!   post effects, a death and respawn, game-mode changes);
//! - `fixtures/world_26_3.bin.zz`, a world capture (default terrain, fixed seed, ticks frozen)
//!   in which the console placed every block 26.3 added (the poplar set, wool and concrete slabs
//!   and stairs, the straw bed, red shrub, shelf mushroom and three poplar leaves) and a few of
//!   their non-default states, and one section with 356 distinct states, which the server
//!   sends with the global palette (`tests/fixtures/world_26_3_console.sh`). The capture keeps
//!   the login, configuration and the play packets the world reads (plus `update_light` and
//!   the new 26.3 ones); the other play packets and the chunks of the far-away teleport were
//!   dropped to keep the file small (the final world is the same with and without them);
//!
//! Checks:
//! - every chunk loads; raw-body and generated-packet paths agree; every block of every chunk
//!   equals `ghast_protocol::types::chunk`'s independent decoder;
//! - `data/probes_26_3.tsv.gz`: `record dimension x y z state` lines of the world capture, each
//!   confirmed by the same server afterwards (`execute if block <x y z> <state>` printed
//!   "Test passed" for all 9227 of them, none left out; ticks frozen and random ticks off
//!   from the start of the capture, the area force-loaded);
//! - the packets 26.3 added are not world state (`add_transient_block` is a one-second render
//!   overlay of the vanilla client, `post_effects` a list of screen shaders);
//! - `fixtures/world_26_3_dims.bin.zz` (+ `data/probes_26_3_dims.tsv.gz`): the nether (its
//!   dimension type sent with full data through a data-pack override), the end and a data-pack
//!   dimension `ghast:tall` (y -128..383): 12079 server-confirmed probes over the four
//!   dimensions, heights from the registry, blocks at the lowest and highest rows;
//! - every biome of the 26.3 registry has a vanilla climate;
//! - state ids against Mojang's 26.3 `blocks.json` report when it is cached.
#![cfg(feature = "v26_3")]

use std::collections::HashMap;
use std::io::Read;

use bytes::Bytes;
use ghast_data::v26_3::{BlockState, STATE_COUNT};
use ghast_protocol::codec::Reader;
use ghast_protocol::types::chunk::Sections;
use ghast_protocol::v26_3::configuration::clientbound::ClientboundConfigurationPacket;
use ghast_protocol::v26_3::play::clientbound::{self as cb, ClientboundPlayPacket};
use ghast_protocol::{PacketSet, RawPacket};
use ghast_world::v26_3::World;
use ghast_world::{Applied, WorldConfig};

const PROTO_FIXTURE: &[u8] =
    include_bytes!("../../ghast-protocol/tests/fixtures/capture_26_3.bin.zz");
const WORLD_FIXTURE: &[u8] = include_bytes!("fixtures/world_26_3.bin.zz");
const PROBES: &[u8] = include_bytes!("data/probes_26_3.tsv.gz");

struct Record {
    state: u8,
    dir: u8,
    raw: RawPacket,
}

fn records(z: &[u8]) -> Vec<Record> {
    let mut data = Vec::new();
    flate2::read::ZlibDecoder::new(z)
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

struct Probe {
    dim: String,
    pos: [i32; 3],
    state: BlockState,
}

fn probes() -> HashMap<usize, Vec<Probe>> {
    let mut s = String::new();
    flate2::read::GzDecoder::new(PROBES)
        .read_to_string(&mut s)
        .unwrap();
    let mut m: HashMap<usize, Vec<Probe>> = HashMap::new();
    for l in s.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        let state = BlockState::parse(f[5]).unwrap_or_else(|| panic!("state {}", f[5]));
        assert_eq!(state.to_string(), f[5], "display round trip");
        m.entry(f[0].parse().unwrap()).or_default().push(Probe {
            dim: f[1].to_string(),
            pos: [
                f[2].parse().unwrap(),
                f[3].parse().unwrap(),
                f[4].parse().unwrap(),
            ],
            state,
        });
    }
    m
}

/// Compares a freshly loaded column with the protocol crate's decoder.
fn check_against_protocol_decoder(w: &World, p: &cb::MapChunk) {
    let min_y = w.min_y().unwrap();
    let col = w.column(p.x, p.z).expect("column loaded");
    let mut n = 0;
    for (j, s) in Sections::new(&p.chunk_data).enumerate() {
        let s = s.unwrap();
        if j >= col.sections().len() {
            break; // trailing data
        }
        n += 1;
        for i in 0..4096 {
            let (x, y, z) = (
                p.x * 16 + (i & 15) as i32,
                min_y + j as i32 * 16 + (i >> 8) as i32,
                p.z * 16 + ((i >> 4) & 15) as i32,
            );
            let want = s.blocks.get(i).unwrap();
            let got = w.block_state(x, y, z).unwrap();
            assert_eq!(
                i32::from(got.id()),
                want,
                "chunk {} {} section {j} index {i}",
                p.x,
                p.z
            );
        }
        let biomes = &col.biomes().unwrap()[j];
        for i in 0..64 {
            assert_eq!(i32::from(biomes.get(i)), s.biomes.get(i).unwrap());
        }
    }
    assert_eq!(n, col.sections().len());
}

fn same_world(a: &World, b: &World) {
    assert_eq!(a.columns().len(), b.columns().len());
    assert_eq!(a.dimension(), b.dimension());
    for (p, ca) in a.columns().iter() {
        let cb = b.column(p.x, p.z).expect("same columns");
        assert_eq!(ca.sections().len(), cb.sections().len());
        for (sa, sb) in ca.sections().iter().zip(cb.sections()) {
            for i in 0..4096 {
                assert_eq!(sa.get(i), sb.get(i));
            }
        }
        assert_eq!(ca.biomes(), cb.biomes());
        assert!(ca.block_entities().eq(cb.block_entities()));
    }
}

struct Replay {
    raw: World,
    typed: World,
    chunks: usize,
    probes_checked: usize,
    sections_by_bits: [usize; 6],
    max_heap_per_column: usize,
}

fn replay(fixture: &[u8], probes: &HashMap<usize, Vec<Probe>>) -> Replay {
    let config = WorldConfig::default().with_block_entities(true);
    let mut rp = Replay {
        raw: World::new(config),
        typed: World::new(config),
        chunks: 0,
        probes_checked: 0,
        sections_by_bits: [0; 6],
        max_heap_per_column: 0,
    };
    let recs = records(fixture);
    for (k, rec) in recs.iter().enumerate() {
        if let Some(ps) = probes.get(&(k + 1)) {
            for p in ps {
                assert_eq!(rp.raw.dimension().unwrap().name, p.dim);
                let [x, y, z] = p.pos;
                assert_eq!(
                    rp.raw.block_state(x, y, z),
                    Some(p.state),
                    "probe {} {x} {y} {z} before record {}",
                    p.dim,
                    k + 1
                );
                assert_eq!(rp.raw.view(x, z).block_state(x, y, z), Some(p.state));
                rp.probes_checked += 1;
            }
        }
        if rec.dir != 0 {
            continue;
        }
        if rec.state == 3 {
            if let Ok(ClientboundConfigurationPacket::RegistryData(p)) =
                ClientboundConfigurationPacket::decode_raw(&rec.raw)
            {
                rp.raw.apply_registry_data(&p);
                rp.typed.apply_registry_data(&p);
            }
            continue;
        }
        if rec.state != 4 {
            continue;
        }
        let a = rp.raw.handle_raw(&rec.raw).expect("raw path");
        let Ok(p) = ClientboundPlayPacket::decode_raw(&rec.raw) else {
            continue;
        };
        let b = rp.typed.handle(&p).expect("typed path");
        assert_eq!(a, b, "{}", p.name());
        if let ClientboundPlayPacket::MapChunk(c) = &p {
            assert_eq!(a, Applied::Changed, "chunk {} {} not loaded", c.x, c.z);
            rp.chunks += 1;
            check_against_protocol_decoder(&rp.raw, c);
            let col = rp.raw.column(c.x, c.z).unwrap();
            for s in col.sections() {
                let k = match s.bits() {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    4 => 3,
                    8 => 4,
                    _ => 5,
                };
                rp.sections_by_bits[k] += 1;
            }
            rp.max_heap_per_column = rp.max_heap_per_column.max(col.heap_bytes());
        }
    }
    if let Some(ps) = probes.get(&(recs.len() + 1)) {
        for p in ps {
            let [x, y, z] = p.pos;
            assert_eq!(
                rp.raw.block_state(x, y, z),
                Some(p.state),
                "final probe {x} {y} {z}"
            );
            rp.probes_checked += 1;
        }
    }
    same_world(&rp.raw, &rp.typed);
    rp
}

#[test]
fn protocol_capture_loads() {
    let rp = replay(PROTO_FIXTURE, &HashMap::new());
    assert!(rp.chunks >= 25, "{}", rp.chunks);
    // The placed blocks of the protocol capture's console script.
    let w = &rp.raw;
    assert_eq!(
        w.block_state(2, -59, 2).unwrap().to_string(),
        "minecraft:glowstone"
    );
    assert_eq!(
        w.block_state(1, -59, 1).unwrap().to_string(),
        "minecraft:sea_lantern"
    );
    assert_eq!(
        w.block_state(0, -57, 0).unwrap().to_string(),
        "minecraft:stone"
    );
}

/// `add_transient_block` and `post_effects` (new in 26.3) leave the world alone. Vanilla
/// 26.3: `ClientPacketListener.handleAddTransientBlockPacket` only queues a `TransientBlock`
/// (one second of real time) for `LevelExtractor`, which hands it to the level renderer — the
/// `ClientLevel` and its collisions never see it; the server sends it from
/// `FallingBlockEntity` after the block has landed (the real block arrives as a block update).
/// `post_effects` sets `LocalPlayer`'s list of screen shaders, read only by `GameRenderer`.
/// `update_light` (absent from the capture) goes only to players for whom the chunk is on the
/// edge of their view (`ChunkHolder.broadcastChanges` → `ChunkMap.getPlayers(pos, true)`);
/// the world keeps no light, so it is not a world packet either.
#[test]
fn new_packets_are_not_world_state() {
    // [add_transient_block, post_effects, update_light] per fixture.
    let count = |fixture: &[u8]| {
        let mut w = World::new(WorldConfig::default());
        let mut n = [0; 3];
        for rec in records(fixture) {
            if rec.dir != 0 || rec.state != 4 {
                continue;
            }
            let a = w.handle_raw(&rec.raw).unwrap();
            match rec.raw.id {
                cb::id::ADD_TRANSIENT_BLOCK => n[0] += 1,
                cb::id::POST_EFFECTS => n[1] += 1,
                cb::id::UPDATE_LIGHT => n[2] += 1,
                _ => continue,
            }
            assert_eq!(a, Applied::NotWorldPacket, "packet {:#x}", rec.raw.id);
            let p = ClientboundPlayPacket::decode_raw(&rec.raw).unwrap();
            assert_eq!(
                w.handle(&p).unwrap(),
                Applied::NotWorldPacket,
                "{}",
                p.name()
            );
        }
        n
    };
    let [transient, post_effects, light] = count(PROTO_FIXTURE);
    assert!(transient >= 2, "{transient}");
    assert!(post_effects >= 2, "{post_effects}");
    // A player standing still: every chunk with a changed light section is inside the view.
    assert_eq!(light, 0);
    // The world capture's player teleported away and back: the chunks then on the edge of its
    // view got their light updates.
    let [_, _, light] = count(WORLD_FIXTURE);
    assert!(light > 0, "{light}");
}

/// Every biome of the 26.3 registry has a vanilla climate (26.3 added `dappled_forest`).
#[test]
fn every_biome_has_a_vanilla_climate() {
    let mut n = 0;
    for rec in records(PROTO_FIXTURE) {
        if rec.dir != 0 || rec.state != 3 {
            continue;
        }
        if let Ok(ClientboundConfigurationPacket::RegistryData(p)) =
            ClientboundConfigurationPacket::decode_raw(&rec.raw)
            && p.id == "minecraft:worldgen/biome"
        {
            for e in &p.entries {
                assert!(
                    ghast_world::climate::Climate::vanilla(&e.key).is_some(),
                    "{}",
                    e.key
                );
                n += 1;
            }
        }
    }
    assert_eq!(n, 67);
}

#[test]
fn world_capture_loads_and_matches_the_server_probes() {
    let probes = probes();
    let rp = replay(WORLD_FIXTURE, &probes);
    assert!(rp.chunks >= 25, "{}", rp.chunks);
    assert_eq!(
        rp.probes_checked,
        probes.values().map(Vec::len).sum::<usize>()
    );
    assert!(rp.probes_checked > PROBES_MIN, "{}", rp.probes_checked);
    // Every block 26.3 added is in the world (placed by the console, see the module docs).
    let w = &rp.raw;
    let mut seen = std::collections::BTreeSet::new();
    for x in GRID.0..GRID.1 {
        for z in GRID.0..GRID.1 {
            let st = w.block_state(x, GRID_Y, z).unwrap();
            seen.insert(st.block().name());
        }
    }
    for name in NEW_BLOCKS {
        assert!(seen.contains(name), "{name} not in the world");
    }
    // The section with 356 distinct states came with the global palette: 16 bits per entry
    // (26.3 is the first version with more than 2^15 block states).
    assert_eq!(ghast_world::v26_3::GLOBAL_BITS, 16);
    let s = &w.column(1, 1).unwrap().sections()[(112 + 64) / 16];
    assert_eq!(s.bits(), 16, "{s:?}");
    let mut distinct = std::collections::BTreeSet::new();
    for i in 0..4096 {
        distinct.insert(s.get(i));
    }
    assert!(distinct.len() > 256, "{}", distinct.len());
    assert!(rp.sections_by_bits[5] > 0);
}

/// Grid of the world capture's placed blocks: x and z range, block row.
const GRID: (i32, i32) = (-20, 24);
const GRID_Y: i32 = 101;
const PROBES_MIN: usize = 9200;

/// The blocks 26.3 added (Mojang's 26.3 `blocks.json` minus 26.2's).
const NEW_BLOCKS: &[&str] = &[
    "black_concrete_slab",
    "black_concrete_stairs",
    "black_wool_slab",
    "black_wool_stairs",
    "blue_concrete_slab",
    "blue_concrete_stairs",
    "blue_wool_slab",
    "blue_wool_stairs",
    "brown_concrete_slab",
    "brown_concrete_stairs",
    "brown_wool_slab",
    "brown_wool_stairs",
    "cyan_concrete_slab",
    "cyan_concrete_stairs",
    "cyan_wool_slab",
    "cyan_wool_stairs",
    "gray_concrete_slab",
    "gray_concrete_stairs",
    "gray_wool_slab",
    "gray_wool_stairs",
    "green_concrete_slab",
    "green_concrete_stairs",
    "green_wool_slab",
    "green_wool_stairs",
    "light_blue_concrete_slab",
    "light_blue_concrete_stairs",
    "light_blue_wool_slab",
    "light_blue_wool_stairs",
    "light_gray_concrete_slab",
    "light_gray_concrete_stairs",
    "light_gray_wool_slab",
    "light_gray_wool_stairs",
    "lime_concrete_slab",
    "lime_concrete_stairs",
    "lime_wool_slab",
    "lime_wool_stairs",
    "magenta_concrete_slab",
    "magenta_concrete_stairs",
    "magenta_wool_slab",
    "magenta_wool_stairs",
    "orange_concrete_slab",
    "orange_concrete_stairs",
    "orange_poplar_leaves",
    "orange_wool_slab",
    "orange_wool_stairs",
    "pink_concrete_slab",
    "pink_concrete_stairs",
    "pink_wool_slab",
    "pink_wool_stairs",
    "poplar_button",
    "poplar_door",
    "poplar_fence",
    "poplar_fence_gate",
    "poplar_hanging_sign",
    "poplar_log",
    "poplar_planks",
    "poplar_pressure_plate",
    "poplar_sapling",
    "poplar_shelf",
    "poplar_sign",
    "poplar_slab",
    "poplar_stairs",
    "poplar_trapdoor",
    "poplar_wall_hanging_sign",
    "poplar_wall_sign",
    "poplar_wood",
    "potted_poplar_sapling",
    "purple_concrete_slab",
    "purple_concrete_stairs",
    "purple_wool_slab",
    "purple_wool_stairs",
    "red_concrete_slab",
    "red_concrete_stairs",
    "red_poplar_leaves",
    "red_shrub",
    "red_wool_slab",
    "red_wool_stairs",
    "shelf_mushroom",
    "straw_bed",
    "stripped_poplar_log",
    "stripped_poplar_wood",
    "white_concrete_slab",
    "white_concrete_stairs",
    "white_wool_slab",
    "white_wool_stairs",
    "yellow_concrete_slab",
    "yellow_concrete_stairs",
    "yellow_poplar_leaves",
    "yellow_wool_slab",
    "yellow_wool_stairs",
];

/// Writes probe candidates (`record dimension x y z state`, final world state) of the world
/// capture for the server check that made `data/probes_26_3.tsv.gz`:
/// `GHAST_PROBE_OUT=<file> cargo test -p ghast-world --features v26_3 --test v26_3 --
/// --ignored`. Every column: 24 positions at the surface and 24 spread over the height; the
/// whole grid of placed blocks and the row above and below it.
#[test]
#[ignore = "tooling: regenerates probe candidates"]
fn dump_probe_candidates() {
    let Some(out) = std::env::var_os("GHAST_PROBE_OUT") else {
        return;
    };
    let rp = replay(WORLD_FIXTURE, &HashMap::new());
    let w = &rp.raw;
    let end = records(WORLD_FIXTURE).len() + 1;
    let mut s = String::new();
    let dim = w.dimension().unwrap().name.clone();
    let air = |x, y, z| {
        w.block_state(x, y, z)
            .is_some_and(|b| b.block().name() == "air")
    };
    let mut cols: Vec<_> = w.columns().iter().map(|(p, _)| p).collect();
    cols.sort_by_key(|p| (p.x, p.z));
    for p in cols {
        for i in 0..24 {
            let (x, z) = (p.x * 16 + (i * 7) % 16, p.z * 16 + (i * 11) % 16);
            // Highest non-air block and the one under it.
            let top = (-64..320).rev().find(|&y| !air(x, y, z)).unwrap_or(-64);
            let y = top - (i % 2);
            let st = w.block_state(x, y, z).unwrap();
            s.push_str(&format!("{end}\t{dim}\t{x}\t{y}\t{z}\t{st}\n"));
            let y = -64 + (i * 37 + p.x * 5 + p.z * 3).rem_euclid(384);
            let st = w.block_state(x, y, z).unwrap();
            s.push_str(&format!("{end}\t{dim}\t{x}\t{y}\t{z}\t{st}\n"));
        }
    }
    for x in GRID.0..GRID.1 {
        for z in GRID.0..GRID.1 {
            for y in GRID_Y - 1..=GRID_Y + 1 {
                let st = w.block_state(x, y, z).unwrap();
                s.push_str(&format!("{end}\t{dim}\t{x}\t{y}\t{z}\t{st}\n"));
            }
        }
    }
    // The global-palette section.
    for x in 16..32 {
        for z in 16..32 {
            for y in 112..118 {
                let st = w.block_state(x, y, z).unwrap();
                s.push_str(&format!("{end}\t{dim}\t{x}\t{y}\t{z}\t{st}\n"));
            }
        }
    }
    std::fs::write(out, s).unwrap();
}

#[test]
fn unloaded_is_not_air() {
    let rp = replay(WORLD_FIXTURE, &HashMap::new());
    let w = &rp.raw;
    assert_eq!(w.block_state(100_000, 64, 100_000), None);
    for (p, _) in w.columns().iter() {
        for i in 0..200 {
            let (x, z) = (p.x * 16 + (i * 7) % 16, p.z * 16 + (i * 11) % 16);
            let y = -64 + (i * 37) % 384;
            assert_eq!(w.view(x, z).block_state(x, y, z), w.block_state(x, y, z));
        }
    }
}

/// The 26.3 block state ids of `ghast-data` against Mojang's report (`--reports`
/// `blocks.json`, in the git-ignored `.cache/mojang/26.3/`): same id space, and every id
/// names the same block and property values. Skipped when the report is not cached.
#[test]
fn state_ids_match_the_mojang_report() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.cache/mojang/26.3/generated/reports/blocks.json"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("skipped: {path} not present");
        return;
    };
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut n = 0;
    let mut mislabelled = std::collections::BTreeSet::new();
    for (name, b) in v.as_object().unwrap() {
        for s in b["states"].as_array().unwrap() {
            let id = s["id"].as_u64().unwrap() as u16;
            let st = BlockState::from_id(id).unwrap_or_else(|| panic!("{name} {id} out of range"));
            assert_eq!(format!("minecraft:{}", st.block().name()), *name, "id {id}");
            if let Some(props) = s["properties"].as_object() {
                for (k, val) in props {
                    let p = ghast_data::v26_3::Property::from_name(k).unwrap();
                    let got = st.get(p);
                    let want = val.as_str().unwrap();
                    if got != Some(want) {
                        mislabelled.insert(k.clone());
                        // Known ghast-data bug: same index, value labelled one lower.
                        let gi = st.get_index(p).unwrap();
                        let wi = b["properties"][k]
                            .as_array()
                            .unwrap()
                            .iter()
                            .position(|v| v == val)
                            .unwrap();
                        assert_eq!(gi, wi, "{name} id {id} {k}: value index differs");
                    }
                }
            }
            n += 1;
        }
    }
    assert_eq!(n, STATE_COUNT);
    // Every property value label matches too (ghast-data once labelled integer properties that
    // start at 1 from 0; found by this test, 2026-11-11).
    assert!(mislabelled.is_empty(), "{mislabelled:?}");
}

/// The swarm path (`SharedChunks`) on the world capture: two sharing worlds return what a
/// plain world returns for every packet, hold the same blocks, keep one copy per shared
/// section, and leave an empty store behind when dropped.
#[test]
fn shared_worlds_replay_the_world_capture() {
    use ghast_world::SharedChunks;
    use ghast_world::paletted::{Section, Shared};
    fn same_storage(a: &Section, b: &Section) -> bool {
        match (a, b) {
            (Section::Shared1(x), Section::Shared1(y)) => Shared::ptr_eq(x, y),
            (Section::Shared2(x), Section::Shared2(y)) => Shared::ptr_eq(x, y),
            (Section::Shared4(x), Section::Shared4(y)) => Shared::ptr_eq(x, y),
            (Section::Shared8(x), Section::Shared8(y)) => Shared::ptr_eq(x, y),
            (Section::SharedDirect(x), Section::SharedDirect(y)) => Shared::ptr_eq(x, y),
            _ => false,
        }
    }
    fn apply(w: &mut World, rec: &Record) -> Option<Applied> {
        if rec.dir != 0 {
            return None;
        }
        match rec.state {
            3 => {
                if let Ok(ClientboundConfigurationPacket::RegistryData(p)) =
                    ClientboundConfigurationPacket::decode_raw(&rec.raw)
                {
                    w.apply_registry_data(&p);
                }
                None
            }
            4 => Some(w.handle_raw(&rec.raw).expect("raw path")),
            _ => None,
        }
    }
    let cache = SharedChunks::new();
    let config = WorldConfig::default().with_block_entities(true);
    let mut plain = World::new(config);
    let mut a = World::new(config);
    let mut b = World::new(config);
    a.set_shared_chunks(Some(cache.clone()));
    b.set_shared_chunks(Some(cache.clone()));
    let mut max_shared = 0;
    for rec in records(WORLD_FIXTURE) {
        let r = apply(&mut plain, &rec);
        assert_eq!(apply(&mut a, &rec), r);
        assert_eq!(apply(&mut b, &rec), r);
        if r.is_some() {
            let mut shared = 0;
            for (p, c) in a.columns().iter() {
                let d = b.column(p.x, p.z).unwrap();
                for (x, y) in c.sections().iter().zip(d.sections()) {
                    assert_eq!(x.is_shared(), y.is_shared(), "{p:?}");
                    if x.is_shared() {
                        assert!(same_storage(x, y), "{p:?}: one copy per key");
                        shared += 1;
                    }
                }
            }
            max_shared = max_shared.max(shared);
        }
    }
    same_world(&plain, &a);
    same_world(&plain, &b);
    assert!(max_shared > 50, "{max_shared}");
    let owned_non_uniform = a
        .columns()
        .iter()
        .flat_map(|(_, c)| c.sections())
        .filter(|s| !s.is_shared() && s.bits() > 0)
        .count();
    assert_eq!(owned_non_uniform, 0, "updated sections stay shared");
    assert_eq!(cache.columns(), a.columns().len());
    assert!(a.heap_bytes() < plain.heap_bytes() / 8);
    drop(a);
    drop(b);
    assert_eq!((cache.sections(), cache.columns()), (0, 0));
}

// ------------------------------------------------------------------ other dimensions

/// Probe candidates of the world `w` (any dimension) for the server check: per column 24
/// positions at the surface and 24 spread over the height, and the lowest and highest rows
/// around (0..4, 0..4).
fn dimension_candidates(w: &World, record: usize, s: &mut String) {
    let dim = w.dimension().unwrap().name.clone();
    let (min_y, height) = (w.min_y().unwrap(), w.height().unwrap());
    let air = |x, y, z| {
        w.block_state(x, y, z)
            .is_some_and(|b| b.block().name() == "air")
    };
    let mut line = |x: i32, y: i32, z: i32| {
        // Outside the height (an empty column of the end: `top - 1`) the server's
        // `execute if block` answers "out of this world": no probe.
        if !(min_y..min_y + height).contains(&y) {
            return;
        }
        let st = w.block_state(x, y, z).unwrap();
        s.push_str(&format!("{record}\t{dim}\t{x}\t{y}\t{z}\t{st}\n"));
    };
    let mut cols: Vec<_> = w.columns().iter().map(|(p, _)| p).collect();
    cols.sort_by_key(|p| (p.x, p.z));
    for p in cols {
        for i in 0..24 {
            let (x, z) = (p.x * 16 + (i * 7) % 16, p.z * 16 + (i * 11) % 16);
            let top = (min_y..min_y + height)
                .rev()
                .find(|&y| !air(x, y, z))
                .unwrap_or(min_y);
            line(x, top - (i % 2), z);
            line(
                x,
                min_y + (i * 37 + p.x * 5 + p.z * 3).rem_euclid(height),
                z,
            );
        }
    }
    for x in 0..4 {
        for z in 0..4 {
            for y in [min_y, min_y + 1, min_y + height - 2, min_y + height - 1] {
                line(x, y, z);
            }
        }
    }
}

/// Reduces a raw dimension capture (`login_26_3` with a capture path) to the configuration
/// state and the play packets the world reads (`GHAST_DIMS_CAPTURE` in,
/// `GHAST_DIMS_FIXTURE_OUT` out), then writes probe candidates of the reduced file before
/// every `respawn` and at its end (`GHAST_PROBE_OUT`):
/// `cargo test -p ghast-world --test v26_3 -- --ignored reduce_dimension_capture`.
#[test]
#[ignore = "tooling: reduces the dimension capture and writes probe candidates"]
fn reduce_dimension_capture() {
    let (Some(inp), Some(out), Some(probes)) = (
        std::env::var_os("GHAST_DIMS_CAPTURE"),
        std::env::var_os("GHAST_DIMS_FIXTURE_OUT"),
        std::env::var_os("GHAST_PROBE_OUT"),
    ) else {
        return;
    };
    let recs = records(&std::fs::read(inp).unwrap());
    let mut kept = Vec::new();
    for rec in recs {
        let keep = match (rec.state, rec.dir) {
            (0..=3, _) => true,
            // Anything a fresh world does not call `NotWorldPacket` (a chunk without a
            // dimension is an error there, still kept).
            (4, 0) => {
                World::new(WorldConfig::default()).handle_raw(&rec.raw).ok()
                    != Some(Applied::NotWorldPacket)
            }
            _ => false,
        };
        if keep {
            kept.push(rec);
        }
    }
    let mut buf = Vec::new();
    let mut s = String::new();
    let mut w = World::new(WorldConfig::default().with_block_entities(true));
    for (k, rec) in kept.iter().enumerate() {
        if rec.state == 4 && rec.raw.id == cb::id::RESPAWN && w.dimension().is_some() {
            dimension_candidates(&w, k + 1, &mut s);
        }
        buf.push(rec.state);
        buf.push(rec.dir);
        put_varint(&mut buf, rec.raw.id);
        put_varint(&mut buf, rec.raw.body.len() as i32);
        buf.extend_from_slice(&rec.raw.body);
        if rec.dir != 0 {
            continue;
        }
        if rec.state == 3 {
            if let Ok(ClientboundConfigurationPacket::RegistryData(p)) =
                ClientboundConfigurationPacket::decode_raw(&rec.raw)
            {
                w.apply_registry_data(&p);
            }
        } else if rec.state == 4 {
            w.handle_raw(&rec.raw).unwrap();
        }
    }
    dimension_candidates(&w, kept.len() + 1, &mut s);
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    std::io::Write::write_all(&mut z, &buf).unwrap();
    std::fs::write(out, z.finish().unwrap()).unwrap();
    std::fs::write(probes, s).unwrap();
}

fn put_varint(out: &mut Vec<u8>, v: i32) {
    let mut v = v as u32;
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

/// The dimension capture (`fixtures/world_26_3_dims.bin.zz`): a fresh vanilla 26.3 world (seed
/// 263) with a test data pack that overrides `minecraft:the_nether`'s dimension type with its
/// own vanilla content (so the server sends that entry's full data, incl. the 26.3 bed and
/// straw-bed rules, instead of a known-pack reference) and adds `ghast:tall` (y -128..383, a
/// flat stem). A spectator player is teleported overworld → nether → end → `ghast:tall` (its
/// bottom, then its top) → overworld; gold blocks at the lowest and highest rows were set before
/// the player arrived (chunk data) and diamond blocks after (block updates). Reduced with
/// `reduce_dimension_capture`; console script `fixtures/world_26_3_dims_console.sh`.
const DIMS_FIXTURE: &[u8] = include_bytes!("fixtures/world_26_3_dims.bin.zz");
/// `record dimension x y z state` lines written before every `respawn` and at the end, each
/// confirmed by the same server afterwards (`execute in <dimension> if block` printed "Test
/// passed" for all of them; ticks frozen, the areas force-loaded).
const DIMS_PROBES: &[u8] = include_bytes!("data/probes_26_3_dims.tsv.gz");

fn dims_probes() -> HashMap<usize, Vec<Probe>> {
    let mut s = String::new();
    flate2::read::GzDecoder::new(DIMS_PROBES)
        .read_to_string(&mut s)
        .unwrap();
    let mut m: HashMap<usize, Vec<Probe>> = HashMap::new();
    for l in s.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        let state = BlockState::parse(f[5]).unwrap_or_else(|| panic!("state {}", f[5]));
        m.entry(f[0].parse().unwrap()).or_default().push(Probe {
            dim: f[1].to_string(),
            pos: [
                f[2].parse().unwrap(),
                f[3].parse().unwrap(),
                f[4].parse().unwrap(),
            ],
            state,
        });
    }
    m
}

#[test]
fn dimension_capture_matches_the_server_probes() {
    let probes = dims_probes();
    let rp = replay(DIMS_FIXTURE, &probes);
    let want = probes.values().map(Vec::len).sum::<usize>();
    assert_eq!(rp.probes_checked, want);
    let dims: std::collections::BTreeSet<_> =
        probes.values().flatten().map(|p| p.dim.as_str()).collect();
    for d in [
        "minecraft:overworld",
        "minecraft:the_nether",
        "minecraft:the_end",
        "ghast:tall",
    ] {
        assert!(dims.contains(d), "no probes in {d}: {dims:?}");
    }
    assert!(want > DIMS_PROBES_MIN, "{want}");
    assert!(rp.chunks > 100, "{}", rp.chunks);
}

const DIMS_PROBES_MIN: usize = 3000;

#[test]
fn dimension_types_come_from_the_registry_or_the_vanilla_table() {
    let recs = records(DIMS_FIXTURE);
    let mut w = World::new(WorldConfig::default());
    let mut seen = Vec::new();
    for rec in &recs {
        if rec.dir != 0 {
            continue;
        }
        if rec.state == 3 {
            if let Ok(ClientboundConfigurationPacket::RegistryData(p)) =
                ClientboundConfigurationPacket::decode_raw(&rec.raw)
            {
                if p.id == "minecraft:dimension_type" {
                    // The overridden nether and the added type come with data, the others not.
                    let mut with_data: Vec<_> = p
                        .entries
                        .iter()
                        .filter(|e| e.value.is_some())
                        .map(|e| e.key.to_string())
                        .collect();
                    with_data.sort();
                    assert_eq!(with_data, ["ghast:tall", "minecraft:the_nether"]);
                }
                w.apply_registry_data(&p);
            }
            continue;
        }
        if rec.state == 4 && (rec.raw.id == cb::id::LOGIN || rec.raw.id == cb::id::RESPAWN) {
            w.handle_raw(&rec.raw).unwrap();
            let d = w.dimension().unwrap();
            seen.push((
                d.name.clone(),
                d.kind.min_y,
                d.kind.height,
                d.kind.logical_height,
                d.kind.fast_lava,
                d.kind.nbt.is_some(),
            ));
        }
    }
    seen.dedup();
    assert_eq!(
        seen,
        [
            ("minecraft:overworld".into(), -64, 384, 384, false, false),
            ("minecraft:the_nether".into(), 0, 256, 128, true, true),
            ("minecraft:the_end".into(), 0, 256, 256, false, false),
            ("ghast:tall".into(), -128, 512, 512, false, true),
            ("minecraft:overworld".into(), -64, 384, 384, false, false),
        ]
    );
}

#[test]
fn dimension_extremes_from_chunks_and_block_updates() {
    // Gold at (1, lowest / highest row, 1) was in the chunk data, diamond at (2, …, 2) came as
    // block updates while the player was there.
    let recs = records(DIMS_FIXTURE);
    let mut w = World::new(WorldConfig::default());
    let gold = BlockState::parse("gold_block").unwrap();
    let diamond = BlockState::parse("diamond_block").unwrap();
    let mut found = HashMap::<String, [bool; 4]>::new();
    for rec in &recs {
        if rec.dir != 0 {
            continue;
        }
        if rec.state == 3 {
            if let Ok(ClientboundConfigurationPacket::RegistryData(p)) =
                ClientboundConfigurationPacket::decode_raw(&rec.raw)
            {
                w.apply_registry_data(&p);
            }
            continue;
        }
        if rec.state != 4 {
            continue;
        }
        w.handle_raw(&rec.raw).unwrap();
        let Some(d) = w.dimension() else { continue };
        if d.name == "minecraft:overworld" || !w.is_column_loaded(0, 0) {
            continue;
        }
        let (lo, hi) = (d.kind.min_y, d.kind.min_y + d.kind.height - 1);
        let f = found.entry(d.name.clone()).or_default();
        f[0] |= w.block_state(1, lo, 1) == Some(gold);
        f[1] |= w.block_state(1, hi, 1) == Some(gold);
        f[2] |= w.block_state(2, lo, 2) == Some(diamond);
        f[3] |= w.block_state(2, hi, 2) == Some(diamond);
        // Outside the height: void air, not unknown.
        assert_eq!(
            w.block_state(1, lo - 1, 1).map(|s| s.block().name()),
            Some("void_air")
        );
        assert_eq!(
            w.block_state(1, hi + 1, 1).map(|s| s.block().name()),
            Some("void_air")
        );
    }
    for d in ["minecraft:the_nether", "minecraft:the_end", "ghast:tall"] {
        assert_eq!(found.get(d), Some(&[true; 4]), "{d}");
    }
}
