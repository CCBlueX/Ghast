//! Attack attributes of held items against the jar (`tests/golden/<v>/item_attacks.jsonl.gz`):
//! for every item of every legacy version, the player's attack damage / attack speed with the
//! item in the main hand, bit for bit.
// The legacy versions only (`ItemAttack`); empty with just modern versions on.
#![cfg(any(feature = "v1_8", feature = "v1_12", feature = "v1_16_5"))]
#![allow(dead_code)] // helpers unused with some version features off

use std::io::{BufRead, BufReader};

use ghast_data::ItemAttack;
use serde_json::Value;

fn golden(version: &str) -> Vec<Value> {
    let path = format!(
        "{}/../../tests/golden/{version}/item_attacks.jsonl.gz",
        env!("CARGO_MANIFEST_DIR")
    );
    let f = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    BufReader::new(flate2::read::GzDecoder::new(f))
        .lines()
        .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
        .collect()
}

fn f64_hex(v: &Value) -> u64 {
    u64::from_str_radix(v[1].as_str().unwrap(), 16).unwrap()
}

/// Returns (items checked, items with modifiers).
fn check(version: &str, lookup: fn(u16) -> ItemAttack, speed: bool) -> (usize, usize) {
    let lines = golden(version);
    assert_eq!(lines[0]["type"], "base");
    let (mut n, mut with) = (0, 0);
    for v in &lines[1..] {
        let id = v["id"].as_u64().unwrap() as u16;
        let a = lookup(id);
        let name = v["name"].as_str().unwrap();
        assert_eq!(
            a.attack_damage().to_bits(),
            f64_hex(&v["attack_damage"]),
            "{version} {name}: attack damage {}",
            a.attack_damage()
        );
        if speed {
            assert_eq!(
                a.attack_speed().unwrap().to_bits(),
                f64_hex(&v["attack_speed"]),
                "{version} {name}: attack speed"
            );
        } else {
            assert_eq!(a.attack_speed(), None);
        }
        n += 1;
        with += usize::from(!v["modifiers"].as_array().unwrap().is_empty());
    }
    (n, with)
}

#[cfg(feature = "v1_8")]
#[test]
fn attacks_1_8_9() {
    assert_eq!(
        check("1.8.9", ghast_data::v1_8::item_attack, false),
        (337, 20)
    );
    // the bare hand and an unknown id
    assert_eq!(ghast_data::v1_8::item_attack(0).attack_damage(), 1.0);
    assert_eq!(ghast_data::v1_8::item_attack(u16::MAX).attack_damage(), 1.0);
}

#[cfg(feature = "v1_12")]
#[test]
fn attacks_1_12_2() {
    assert_eq!(
        check("1.12.2", ghast_data::v1_12::item_attack, true),
        (411, 25)
    );
    let sword = ghast_data::v1_12::item_attack(276); // diamond_sword
    assert_eq!(sword.attack_damage(), 7.0);
    assert_eq!(sword.attack_speed(), Some(4.0 + f64::from(-2.4f32)));
}

#[cfg(feature = "v1_16_5")]
#[test]
fn attacks_1_16_5() {
    assert_eq!(
        check("1.16.5", ghast_data::v1_16_5::item_attack, true),
        (976, 31)
    );
    let trident = ghast_data::v1_16_5::Item::from_name("trident")
        .unwrap()
        .id();
    assert_eq!(
        ghast_data::v1_16_5::item_attack(trident).attack_damage(),
        9.0
    );
}
