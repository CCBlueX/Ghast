//! Replays the legacy creative mode vectors of the oracle (`oracle/run.sh creative-clicks`,
//! `CreativeDump.java`): the real client's creative inventory screen (inventory and item tabs,
//! the listener's broadcasts, server slots while it is open, reopening), the pick block key in
//! creative mode and window clicks in creative mode (middle-click clone). Every packet ghast
//! sends must equal the real client's bytes, in order, and window 0, the open chest, the cursor
//! and the selected hotbar slot must equal the client's afterwards.
//!
//! Committed vectors: `tests/golden/<ver>/clicks_creative_seed1.jsonl.gz`. Bigger runs:
//! `GHAST_CREATIVE_VECTORS_1_8` / `_1_12` / `_1_16` = path, then
//! `cargo test -p ghast-inventory --release --test oracle_creative_legacy -- --nocapture`.
#![cfg(all(feature = "v1_8", feature = "v1_12", feature = "v1_16_5"))]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use bytes::{Bytes, BytesMut};
use ghast_inventory::{
    Click, CreativePacket, CreativeTab, Inventory, OUTSIDE, Outgoing, Stack, Version, WindowKind,
    from_legacy_slot, from_modern_slot,
};
use ghast_protocol::codec::{Encode, decode_exact};
use ghast_protocol::types::slot::{legacy, modern};
use serde_json::Value;

fn hex(s: &str) -> Bytes {
    let b: Vec<u8> = (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect();
    Bytes::from(b)
}

fn to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn stack(v: Version, h: &Value) -> Option<Stack> {
    let b = hex(h.as_str().unwrap());
    match v {
        Version::V1_8 | Version::V1_12 => {
            from_legacy_slot(decode_exact::<legacy::Slot>(&b).unwrap())
        }
        _ => from_modern_slot(decode_exact::<modern::Slot>(&b).unwrap()),
    }
}

fn stacks(v: Version, a: &Value) -> Vec<Option<Stack>> {
    a.as_array().unwrap().iter().map(|h| stack(v, h)).collect()
}

fn click_of(slot: i16, button: u8, mode: u8) -> Click {
    match mode {
        0 => Click::Pickup {
            slot,
            right: button == 1,
        },
        1 => Click::QuickMove {
            slot,
            right: button == 1,
        },
        2 => Click::Swap {
            slot,
            hotbar: button,
        },
        3 => Click::Clone { slot },
        4 => Click::Drop {
            slot,
            all: button == 1,
        },
        6 => Click::PickupAll { slot },
        m => panic!("mode {m}"),
    }
}

/// A creative packet as the dump writes it: `c` + body (a swing by its class name).
fn creative_hex(v: Version, p: &CreativePacket) -> String {
    if *p == CreativePacket::Swing {
        return "o:HandSwingC2SPacket".into();
    }
    let mut b = BytesMut::new();
    match v {
        Version::V1_8 => p.to_v1_8().unwrap().encode(&mut b).unwrap(),
        Version::V1_12 => p.to_v1_12_2().unwrap().encode(&mut b).unwrap(),
        Version::V1_16_5 => p.to_v1_16_5().unwrap().encode(&mut b).unwrap(),
        other => unimplemented!("{other:?}"),
    }
    format!("c{}", to_hex(&b))
}

/// The packets of an `Outgoing` (and the creative echo after an opening) as the dump writes them.
fn packets(v: Version, o: Option<Outgoing>, echo: Vec<CreativePacket>) -> Vec<String> {
    let mut out = Vec::new();
    match o {
        None => {}
        Some(Outgoing::Creative(list)) => out.extend(list.iter().map(|p| creative_hex(v, p))),
        Some(Outgoing::OpenInventory) => out.push("o:ClientStatusC2SPacket".into()),
        Some(Outgoing::CloseWindow(_)) => out.push(if v == Version::V1_16_5 {
            "o:CloseHandledScreenC2SPacket".into()
        } else {
            "o:GuiCloseC2SPacket".into()
        }),
        Some(Outgoing::Click(c)) => {
            for _ in 0..c.swings {
                out.push("o:HandSwingC2SPacket".into());
            }
            let mut b = BytesMut::new();
            match v {
                Version::V1_8 => c.to_v1_8().encode(&mut b).unwrap(),
                Version::V1_12 => c.to_v1_12_2().encode(&mut b).unwrap(),
                Version::V1_16_5 => c.to_v1_16_5().encode(&mut b).unwrap(),
                other => unimplemented!("{other:?}"),
            }
            out.push(format!("w{}", to_hex(&b)));
        }
        Some(other) => out.push(format!("unexpected {other:?}")),
    }
    out.extend(echo.iter().map(|p| creative_hex(v, p)));
    out
}

/// Packet lists equal: byte for byte, except that 1.16.5 stacks (creative actions, window
/// clicks) are compared like the server compares them (`NbtCompound.copy` builds a `HashMap`, so vanilla's own copies can
/// order compound keys differently).
fn same_packets(v: Version, got: &[String], want: &[String]) -> bool {
    if v != Version::V1_16_5 {
        return got == want;
    }
    got.len() == want.len()
        && got.iter().zip(want).all(|(g, w)| {
            g == w
                || (g.starts_with('w') && w.starts_with('w') && {
                    let dec = |h: &str| {
                        let b = hex(&h[1..]);
                        let p: ghast_protocol::v1_16_5::play::serverbound::WindowClick =
                            decode_exact(&b).unwrap();
                        let item = from_modern_slot(p.item.clone());
                        (p.window_id, p.slot, p.mouse_button, p.action, p.mode, item)
                    };
                    let (a, b) = (dec(g), dec(w));
                    (a.0, a.1, a.2, a.3, a.4) == (b.0, b.1, b.2, b.3, b.4)
                        && ghast_inventory::stacks_equal(a.5.as_ref(), b.5.as_ref())
                })
                || (g.starts_with('c') && w.starts_with('c') && {
                    let dec = |h: &str| {
                        let b = hex(&h[1..]);
                        let p: ghast_protocol::v1_16_5::play::serverbound::SetCreativeSlot =
                            decode_exact(&b).unwrap();
                        (p.slot, from_modern_slot(p.item))
                    };
                    let (a, b) = (dec(g), dec(w));
                    a.0 == b.0 && ghast_inventory::stacks_equal(a.1.as_ref(), b.1.as_ref())
                })
        })
}

fn want(a: &Value) -> Vec<String> {
    a.as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap().to_owned())
        .collect()
}

fn compare(inv: &Inventory, v: Version, st: &Value, at: &str, d: &mut Vec<String>) {
    for (i, w) in stacks(v, &st["w0"]).iter().enumerate() {
        let got = inv.window0_slot(i);
        if !ghast_inventory::stacks_equal(got, w.as_ref()) {
            d.push(format!("{at}: w0 {i}: ghast {got:?}, client {w:?}"));
        }
    }
    if !st["screen"].is_null() {
        for (i, w) in stacks(v, &st["screen"]).iter().enumerate() {
            if !ghast_inventory::stacks_equal(inv.slot(i), w.as_ref()) {
                d.push(format!(
                    "{at}: chest {i}: ghast {:?}, client {w:?}",
                    inv.slot(i)
                ));
            }
        }
    }
    let c = stack(v, &st["cursor"]);
    if !ghast_inventory::stacks_equal(inv.cursor(), c.as_ref()) {
        d.push(format!(
            "{at}: cursor ghast {:?}, client {c:?}",
            inv.cursor()
        ));
    }
    let sel = st["sel"].as_u64().unwrap() as u8;
    if inv.selected() != sel {
        d.push(format!(
            "{at}: selected ghast {}, client {sel}",
            inv.selected()
        ));
    }
}

fn tab_of(t: i64) -> CreativeTab {
    if t == 11 {
        CreativeTab::Inventory
    } else {
        CreativeTab::Items
    }
}

#[derive(Default, Debug)]
struct Stats {
    cases: usize,
    events: usize,
    packets: usize,
    diffs: Vec<String>,
}

fn replay_case(v: Version, c: &Value, s: &mut Stats) {
    let name = format!("case {}", c["case"]);
    let kind = c["kind"].as_str().unwrap();
    let mut inv = Inventory::new(v).unwrap();
    inv.set_creative(true);
    inv.on_held_slot(c["selected"].as_i64().unwrap() as i8);
    s.cases += 1;
    let d = &mut s.diffs;
    if kind == "open_window" {
        replay_open_window(v, c, s);
        return;
    }
    match kind {
        "screen" => {
            // the listener's last broadcast: open and close the screen once over those stacks
            inv.on_window_items(0, stacks(v, &c["last"]));
            inv.tick();
            let _ = inv.open_inventory().unwrap();
            let _ = inv.take_creative_echo_legacy();
            inv.tick();
            inv.close().unwrap();
            inv.tick();
            inv.on_window_items(0, stacks(v, &c["w0"]));
            inv.set_creative_tab_legacy(tab_of(c["tab"].as_i64().unwrap()));
            let o = inv.open_inventory().unwrap();
            let echo = inv.take_creative_echo_legacy();
            let got = packets(v, o, echo);
            s.packets += got.len();
            if !same_packets(v, &got, &want(&c["open"])) {
                d.push(format!(
                    "{name} open: ghast {got:?}, client {:?}",
                    want(&c["open"])
                ));
            }
        }
        "pick" => inv.on_window_items(0, stacks(v, &c["w0"])),
        _ => {
            inv.on_window_items(0, stacks(v, &c["w0"]));
            inv.tick();
            let sync = c["sync"].as_i64().unwrap() as i32;
            inv.on_open_window(sync, Some(WindowKind::Chest { rows: 3 }), "{}".into());
            let mut all = stacks(v, &c["screen"]);
            all.extend(stacks(v, &c["w0"])[9..45].iter().cloned());
            inv.on_window_items(sync, all);
            inv.on_set_slot(-1, -1, stack(v, &c["cursor"]));
        }
    }
    compare(&inv, v, c, &format!("{name} start"), d);
    for (n, e) in c["events"].as_array().unwrap().iter().enumerate() {
        s.events += 1;
        inv.tick();
        let at = format!("{name} event {n} {e:?}")
            .chars()
            .take(160)
            .collect::<String>();
        let got: Vec<String> = if let Some(t) = e["tab"].as_i64() {
            inv.set_creative_tab_legacy(tab_of(t));
            Vec::new()
        } else if e["reopen"] == true {
            let closed = inv.close().unwrap();
            inv.tick();
            let mut p = packets(v, Some(closed), Vec::new());
            let o = inv.open_inventory().unwrap();
            let echo = inv.take_creative_echo_legacy();
            p.extend(packets(v, o, echo));
            p
        } else if let Some(ws) = e["server_slot"].as_array() {
            inv.on_set_slot(
                ws[0].as_i64().unwrap() as i32,
                ws[1].as_i64().unwrap() as i16,
                stack(v, &e["item"]),
            );
            Vec::new()
        } else if !e["pick"].is_null() {
            inv.on_held_slot(e["selected"].as_i64().unwrap() as i8);
            let r = if let Some(p) = e["pick"].as_array() {
                // 1.8: item, damage, has subtypes
                let pick = Stack::new(
                    p[0].as_i64().unwrap() as i32,
                    1,
                    p[1].as_i64().unwrap() as i16,
                );
                inv.pick_block_legacy(&pick, p[2].as_bool().unwrap())
            } else {
                inv.pick_block_legacy(&stack(v, &e["pick"]).unwrap(), false)
            };
            match r {
                Ok(o) => packets(v, o, Vec::new()),
                Err(err) => vec![format!("refused {err:?}")],
            }
        } else if let Some(saved) = e["load_hotbar"].as_array() {
            let saved: [Option<Stack>; 9] = std::array::from_fn(|k| stack(v, &saved[k]));
            match inv.creative_load_hotbar_legacy(&saved) {
                Ok(o) => packets(v, Some(o), Vec::new()),
                Err(err) => vec![format!("refused {err:?}")],
            }
        } else {
            let k = e["click"].as_array().unwrap();
            let (slot, button, mode) = (
                k[0].as_i64().unwrap() as i16,
                k[1].as_u64().unwrap() as u8,
                k[2].as_u64().unwrap() as u8,
            );
            let click = click_of(slot, button, mode);
            let r = if e["menu"].is_null() {
                inv.click(click)
            } else {
                inv.creative_menu_click(stack(v, &e["menu"]), click)
            };
            let r = match r {
                Ok(o) => packets(v, Some(o), Vec::new()),
                Err(err) => vec![format!("refused {err:?}")],
            };
            if kind == "window" {
                // the server accepts the click
                if let Some(p) = r.iter().find(|p| p.starts_with('w')) {
                    let body = hex(&p[1..]);
                    let action = i16::from_be_bytes([body[4], body[5]]);
                    inv.on_transaction(c["sync"].as_i64().unwrap() as i8, action, true);
                }
            }
            r
        };
        s.packets += got.len();
        let w = want(&e["packets"]);
        if !same_packets(v, &got, &w) {
            d.push(format!("{at}: packets ghast {got:?}, client {w:?}"));
        }
        let before = d.len();
        compare(&inv, v, e, &at, d);
        if d.len() > before {
            return; // one difference would cascade
        }
    }
}

/// 1.16.5: a server window opens over window 0's screen while a stack is carried.
fn replay_open_window(v: Version, c: &Value, s: &mut Stats) {
    let name = format!("case {}", c["case"]);
    let survival = c["survival"].as_bool().unwrap();
    let mut inv = Inventory::new(v).unwrap();
    inv.set_creative(!survival);
    inv.on_held_slot(c["selected"].as_i64().unwrap() as i8);
    inv.on_window_items(0, stacks(v, &c["w0"]));
    inv.tick();
    let carried = stack(v, &c["carried"]);
    let mut got = Vec::new();
    if survival {
        got.extend(packets(v, inv.open_inventory().unwrap(), Vec::new()));
        inv.on_set_slot(-1, -1, carried);
    } else {
        inv.set_creative_tab_legacy(tab_of(c["tab"].as_i64().unwrap()));
        let o = inv.open_inventory().unwrap();
        let echo = inv.take_creative_echo_legacy();
        got.extend(packets(v, o, echo));
        // the carried stack, as a pickup from an item tab's menu leaves it
        if carried.is_some() {
            inv.set_creative_tab_legacy(CreativeTab::Items);
            inv.tick();
            inv.creative_menu_click(
                carried,
                Click::Pickup {
                    slot: 0,
                    right: false,
                },
            )
            .unwrap();
        }
    }
    if !same_packets(v, &got, &want(&c["open"])) {
        s.diffs.push(format!("{name} open: ghast {got:?}"));
    }
    let e = &c["events"][0];
    s.events += 1;
    let open = ghast_protocol::v1_16_5::play::clientbound::OpenWindow {
        window_id: e["open_window"].as_i64().unwrap() as i32,
        inventory_type: 2, // generic_9x3
        window_title: "{}".into(),
    };
    let o = inv.apply_v1_16_5(
        &ghast_protocol::v1_16_5::play::clientbound::ClientboundPlayPacket::OpenWindow(open),
    );
    let got = match o {
        Some(Outgoing::Swing) => vec!["o:HandSwingC2SPacket".to_owned()],
        None => Vec::new(),
        other => vec![format!("unexpected {other:?}")],
    };
    s.packets += got.len();
    if got != want(&e["packets"]) {
        s.diffs.push(format!(
            "{name} open_window: ghast {got:?}, client {:?}",
            want(&e["packets"])
        ));
    }
    compare(&inv, v, e, &format!("{name} open_window"), &mut s.diffs);
}

fn replay(v: Version, path: &Path) -> Stats {
    let f = std::fs::File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut s = Stats::default();
    for line in BufReader::new(flate2::read::GzDecoder::new(f)).lines() {
        let c: Value = serde_json::from_str(&line.unwrap()).unwrap();
        replay_case(v, &c, &mut s);
    }
    s
}

fn check(v: Version, path: PathBuf) {
    let s = replay(v, &path);
    eprintln!(
        "{v:?} creative: {} cases, {} events, {} packets, {} differences",
        s.cases,
        s.events,
        s.packets,
        s.diffs.len()
    );
    for d in s.diffs.iter().take(20) {
        eprintln!("  {d}");
    }
    assert!(s.diffs.is_empty(), "{} differences", s.diffs.len());
}

fn golden(v: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden")
        .join(v)
        .join("clicks_creative_seed1.jsonl.gz")
}

#[test]
fn creative_1_16_5_matches_the_real_client() {
    let path = std::env::var_os("GHAST_CREATIVE_VECTORS_1_16")
        .map_or_else(|| golden("1.16.5"), PathBuf::from);
    check(Version::V1_16_5, path);
}

#[test]
fn creative_1_12_2_matches_the_real_client() {
    let path = std::env::var_os("GHAST_CREATIVE_VECTORS_1_12")
        .map_or_else(|| golden("1.12.2"), PathBuf::from);
    check(Version::V1_12, path);
}

#[test]
fn creative_1_8_9_matches_the_real_client() {
    let path = std::env::var_os("GHAST_CREATIVE_VECTORS_1_8")
        .map_or_else(|| golden("1.8.9"), PathBuf::from);
    check(Version::V1_8, path);
}

#[test]
fn creative_screen_refuses_what_it_does_not_model() {
    use ghast_inventory::{ClickError, DragKind, DragStage};
    for v in [Version::V1_8, Version::V1_12, Version::V1_16_5] {
        let mut inv = Inventory::new(v).unwrap();
        inv.set_creative(true);
        inv.set_creative_tab_legacy(CreativeTab::Inventory);
        inv.tick();
        let _ = inv.open_inventory().unwrap();
        inv.tick();
        // a drag
        let drag = Click::QuickCraft {
            slot: OUTSIDE,
            stage: DragStage::Start,
            kind: DragKind::Split,
        };
        assert_eq!(inv.click(drag), Err(ClickError::Unpredictable), "{v:?}");
        // the crafting grid is not on the screen
        let grid = Click::Pickup {
            slot: 1,
            right: false,
        };
        assert_eq!(inv.click(grid), Err(ClickError::InvalidSlot), "{v:?}");
        // the menu needs an item tab
        assert_eq!(
            inv.creative_menu_click(None, grid),
            Err(ClickError::NoScreen),
            "{v:?}"
        );
    }
}
