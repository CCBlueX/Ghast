//! 1.12.2 item use classes against the real client (`tests/golden/1.12.2/air_use.jsonl.gz`,
//! oracle `AirUseDump`): for every item, the class that declares its use in the air must be the
//! one `ghast_data::v1_12::item_use::use_class` gives.
#![cfg(feature = "v1_12")]

use std::io::{BufRead, BufReader};

use ghast_data::v1_12::item_use::{always_edible, class_names, is_food, use_class};

#[test]
fn use_classes_match_the_oracle() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden/1.12.2/air_use.jsonl.gz");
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
                c["class"]
            ));
        }
        if is_food(id) != c["food"].as_bool().unwrap() {
            diffs.push(format!("{} ({id}): food {}", c["class"], is_food(id)));
        }
        if is_food(id) && always_edible(id) != c["always"].as_bool().unwrap() {
            diffs.push(format!(
                "{} ({id}): always edible {}",
                c["class"],
                always_edible(id)
            ));
        }
    }
    assert_eq!(items, 411, "item facts");
    assert!(diffs.is_empty(), "{diffs:#?}");
}
