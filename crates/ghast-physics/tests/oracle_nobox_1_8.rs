//! 1.8.9 states without a collision box (`Block.getCollisionBox == null`, what a filled bucket's
//! ray passes) against the real client: the `nobox` facts of `tests/golden/1.8.9/air_use.jsonl.gz`
//! (oracle `AirUseDump`) list every registered state whose box is null;
//! `ghast_physics::v1_8::no_collision_box` must give exactly those.
#![cfg(feature = "v1_8")]

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};

use ghast_data::v1_8::BlockState;

#[test]
fn no_collision_box_matches_the_oracle() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden/1.8.9/air_use.jsonl.gz");
    let f = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut want = None;
    for line in BufReader::new(flate2::read::GzDecoder::new(f)).lines() {
        let c: serde_json::Value = serde_json::from_str(&line.unwrap()).unwrap();
        if c["type"] == "nobox" {
            want = Some(
                c["raws"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| r.as_u64().unwrap() as u16)
                    .collect::<BTreeSet<u16>>(),
            );
            break;
        }
    }
    let want = want.expect("nobox facts");
    let mut diffs = Vec::new();
    let mut registered = 0;
    for raw in 0..(256u16 << 4) {
        let s = BlockState::from_raw_vanilla(raw);
        if s.raw() != raw || !s.is_registered() {
            continue;
        }
        registered += 1;
        let got = ghast_physics::v1_8::no_collision_box(s);
        if got != want.contains(&raw) {
            diffs.push(format!(
                "{}:{} ({raw}): ghast {got}",
                s.block().id(),
                s.meta()
            ));
        }
    }
    assert!(registered > 400, "registered states");
    assert!(diffs.is_empty(), "{diffs:#?}");
}
