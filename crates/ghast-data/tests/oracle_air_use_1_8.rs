//! 1.8.9 item use classes against the real client (`tests/golden/1.8.9/air_use.jsonl.gz`,
//! oracle `AirUseDump`): for every item, the class that declares its `onStartUse` must be the
//! one `ghast_data::v1_8::item_use::use_class` gives, and the food facts (hunger points too) and
//! stack sizes must be the jar's.
#![cfg(feature = "v1_8")]

use std::io::{BufRead, BufReader};

use ghast_data::v1_8::Item;
use ghast_data::v1_8::item_use::{always_edible, class_names, food_points, is_food, use_class};

#[test]
fn use_classes_match_the_oracle() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden/1.8.9/air_use.jsonl.gz");
    let f = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut items = 0;
    let mut diffs = Vec::new();
    for line in BufReader::new(flate2::read::GzDecoder::new(f)).lines() {
        let c: serde_json::Value = serde_json::from_str(&line.unwrap()).unwrap();
        if c["type"] != "item" {
            break;
        }
        items += 1;
        let id = c["id"].as_u64().unwrap() as u16;
        let want = c["use"].as_str().unwrap();
        let got = use_class(id);
        if !got.is_some_and(|g| class_names(g).contains(&want)) {
            diffs.push(format!(
                "{} ({id}): ghast {got:?}, client {want}",
                c["name"]
            ));
        }
        if is_food(id) != c["food"].as_bool().unwrap() {
            diffs.push(format!("{} ({id}): food {}", c["name"], is_food(id)));
        }
        if always_edible(id) != c["always"].as_bool().unwrap() {
            diffs.push(format!(
                "{} ({id}): always edible {}",
                c["name"],
                always_edible(id)
            ));
        }
        let points = c["points"].as_u64().unwrap();
        let ours = food_points(id).map(u64::from);
        if ours != (points > 0).then_some(points) {
            diffs.push(format!(
                "{} ({id}): hunger points {ours:?}, client {points}",
                c["name"]
            ));
        }
        let max = c["max"].as_u64().unwrap();
        let ours = Item::from_id(id).map(|i| u64::from(i.info().stack_size));
        if ours != Some(max) {
            diffs.push(format!(
                "{} ({id}): stack size {ours:?}, client {max}",
                c["name"]
            ));
        }
    }
    assert_eq!(items, 337, "item facts");
    assert!(diffs.is_empty(), "{diffs:#?}");
}
