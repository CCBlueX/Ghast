//! Dimension tour (26.x): teleports itself into the nether, back to the overworld, into the end
//! and into the lowest and highest rows of a data-pack dimension (`ghast:tall`, y -128..383, if
//! the server has it: `--tall`), dies in the nether and respawns in the overworld. At every stop
//! it waits for the chunk under its feet, walks a few blocks, stands still and compares its own
//! position and dimension with the server's (`/data get entity @s Pos` / `Dimension`): bit for
//! bit. Prints `STOP <name> OK` or `STOP <name> MISMATCH`, then `TOUR PASS` / `TOUR FAIL`.
//!
//! The bot must be opped (it runs `forceload`, `fill`, `tp`, `kill` and `data` itself).
//!
//! ```text
//! cargo run -p ghast --release --example dimension_tour -- --host 127.0.0.1 --port 25634 \
//!     --username GhastBot2 --version 26.3 [--tall]
//! ```

mod support;

use std::collections::VecDeque;

use ghast::{Behavior, Controls, Interests, TickContext};

#[derive(Debug, Clone)]
enum Step {
    /// Run a command.
    Cmd(String),
    /// Stand still.
    Wait(u32),
    /// Wait until the bot is in this dimension, the column under it is loaded, and it stood
    /// on something (or 200 ticks passed).
    Arrive(&'static str),
    /// Die (`/kill @s`), respawn, then `Arrive`.
    DieAndRespawn(&'static str),
    /// Walk forward (yaw 0, +z) this many ticks.
    Walk(u32),
    /// Stand still, then compare with the server (stop name).
    Check(&'static str),
}

struct Tour {
    steps: VecDeque<Step>,
    ticks: u32,
    /// The pose and dimension logged for the pending check: (name, x, y, z, dimension).
    pending: Option<(&'static str, [f64; 3], String)>,
    server_pos: Option<[f64; 3]>,
    server_dim: Option<String>,
    ok: u32,
    bad: u32,
    sent_respawn: bool,
}

/// Commands that put a stone platform at (-2..8, y - 1, -2..8) with air above in `dim`.
fn platform(dim: &str, y: i32) -> Vec<Step> {
    vec![
        Step::Cmd(format!("/execute in {dim} run forceload add -16 -16 15 15")),
        Step::Wait(40),
        Step::Cmd(format!(
            "/execute in {dim} run fill -2 {} -2 8 {} 8 stone",
            y - 1,
            y - 1
        )),
        Step::Cmd(format!(
            "/execute in {dim} run fill -2 {y} -2 8 {} 8 air",
            y + 2
        )),
        Step::Cmd(format!("/execute in {dim} run tp @s 0.5 {y} 0.5")),
    ]
}

fn stop(dim: &'static str, name: &'static str, y: i32) -> Vec<Step> {
    let mut v = platform(dim, y);
    v.extend([Step::Arrive(dim), Step::Walk(30), Step::Check(name)]);
    v
}

/// Parses `... entity data: [1.0d, 2.0d, 3.0d]`.
fn parse_pos(s: &str) -> Option<[f64; 3]> {
    let a = s.rfind('[')?;
    let b = s.rfind(']')?;
    let v: Vec<f64> = s[a + 1..b]
        .split(',')
        .map(|t| t.trim().trim_end_matches('d').parse().ok())
        .collect::<Option<_>>()?;
    (v.len() == 3).then(|| [v[0], v[1], v[2]])
}

impl Tour {
    fn new(tall: bool) -> Tour {
        let mut s = Vec::new();
        s.push(Step::Wait(60));
        s.extend(stop("minecraft:the_nether", "nether", 100));
        s.extend(stop("minecraft:overworld", "overworld", 150));
        s.extend(stop("minecraft:the_end", "end", 80));
        if tall {
            // The flat floor's top is y -125 (bedrock, 2 stone, grass from -128).
            s.extend([
                Step::Cmd("/execute in ghast:tall run forceload add -16 -16 15 15".into()),
                Step::Wait(40),
                Step::Cmd("/execute in ghast:tall run tp @s 0.5 -124 0.5".into()),
                Step::Arrive("ghast:tall"),
                Step::Walk(30),
                Step::Check("tall bottom"),
            ]);
            s.extend(stop("ghast:tall", "tall top", 382));
        }
        s.extend(stop("minecraft:the_nether", "nether again", 100));
        s.extend([
            Step::DieAndRespawn("minecraft:overworld"),
            Step::Walk(30),
            Step::Check("respawned in the overworld"),
        ]);
        Tour {
            steps: s.into(),
            ticks: 0,
            pending: None,
            server_pos: None,
            server_dim: None,
            ok: 0,
            bad: 0,
            sent_respawn: false,
        }
    }

    fn arrived(ctx: &TickContext<'_>, dim: &str) -> bool {
        let p = ctx.pose().pos;
        let (cx, cz) = ((p.x.floor() as i32) >> 4, (p.z.floor() as i32) >> 4);
        ctx.dimension() == dim && ctx.world().is_column_loaded(cx, cz)
    }
}

impl Behavior for Tour {
    fn name(&self) -> &str {
        "dimension_tour"
    }

    fn interests(&self) -> Interests {
        Interests::CHAT
    }

    fn tick(&mut self, ctx: &mut TickContext<'_>) {
        for m in &ctx.events().chat {
            let t = m.plain();
            log::info!("chat: {t}");
            if t.contains("entity data") || t.contains("data.entity.query") {
                if let Some(p) = parse_pos(&t) {
                    self.server_pos = Some(p);
                } else if let (Some(a), Some(b)) = (t.find('"'), t.rfind('"'))
                    && b > a
                {
                    self.server_dim = Some(t[a + 1..b].to_string());
                }
            }
        }
        if ctx.events().respawned {
            log::info!("respawned into {}", ctx.dimension());
        }
        for t in &ctx.events().teleports {
            log::info!("teleport {t:?}");
        }
        ctx.set_controls(Controls::NONE);
        let Some(step) = self.steps.front().cloned() else {
            log::info!(
                "TOUR {} ({} ok, {} mismatches)",
                if self.bad == 0 && self.ok > 0 {
                    "PASS"
                } else {
                    "FAIL"
                },
                self.ok,
                self.bad
            );
            ctx.disconnect("tour done");
            return;
        };
        self.ticks += 1;
        let next = match step {
            Step::Cmd(c) => {
                log::info!("> {c}");
                ctx.chat(c);
                true
            }
            Step::Wait(n) => self.ticks >= n,
            Step::Arrive(dim) => {
                let ready = Tour::arrived(ctx, dim) && self.ticks >= 20;
                if ready || self.ticks >= 200 {
                    let p = ctx.pose().pos;
                    log::info!(
                        "arrived in {} at {} {} {} after {} ticks (loaded {}, build height {:?})",
                        ctx.dimension(),
                        p.x,
                        p.y,
                        p.z,
                        self.ticks,
                        ready,
                        ctx.world().build_height()
                    );
                    // A little longer for the landing.
                    self.steps[0] = Step::Wait(20);
                    self.ticks = 0;
                    return;
                }
                false
            }
            Step::DieAndRespawn(dim) => {
                if self.ticks == 1 {
                    ctx.chat("/kill @s");
                }
                if ctx.is_dead() && self.ticks > 25 && !self.sent_respawn {
                    log::info!("dead in {}, respawning", ctx.dimension());
                    self.sent_respawn = ctx.respawn();
                }
                if self.sent_respawn && !ctx.is_dead() {
                    self.steps[0] = Step::Arrive(dim);
                    self.ticks = 0;
                    return;
                }
                self.ticks >= 400
            }
            Step::Walk(n) => {
                ctx.set_aim(0.0, 0.0);
                ctx.set_controls(Controls {
                    forward: true,
                    ..Controls::NONE
                });
                self.ticks > n
            }
            Step::Check(name) => {
                if self.ticks == 40 {
                    let p = ctx.pose().pos;
                    log::info!(
                        "final pose {name}: {} {} {} in {} (bits {:016x} {:016x} {:016x})",
                        p.x,
                        p.y,
                        p.z,
                        ctx.dimension(),
                        p.x.to_bits(),
                        p.y.to_bits(),
                        p.z.to_bits()
                    );
                    self.pending = Some((name, [p.x, p.y, p.z], ctx.dimension().to_string()));
                    self.server_pos = None;
                    self.server_dim = None;
                    ctx.chat("/data get entity @s Pos");
                    ctx.chat("/data get entity @s Dimension");
                }
                if self.ticks == 80 {
                    let (name, pos, dim) = self.pending.take().unwrap();
                    let same_pos = self
                        .server_pos
                        .is_some_and(|s| (0..3).all(|i| s[i].to_bits() == pos[i].to_bits()));
                    let same_dim = self.server_dim.as_deref() == Some(dim.as_str());
                    if same_pos && same_dim {
                        self.ok += 1;
                        log::info!("STOP {name} OK");
                    } else {
                        self.bad += 1;
                        log::warn!(
                            "STOP {name} MISMATCH: bot {pos:?} {dim}, server {:?} {:?}",
                            self.server_pos,
                            self.server_dim
                        );
                    }
                }
                self.ticks > 80
            }
        };
        if next {
            self.steps.pop_front();
            self.ticks = 0;
            self.sent_respawn = false;
        }
    }
}

fn main() {
    let tall = std::env::args().any(|a| a == "--tall");
    let args: Vec<String> = std::env::args().skip(1).filter(|a| a != "--tall").collect();
    let opts = support::Options::parse_from(args);
    support::init_logger(opts.verbose);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    rt.block_on(async {
        let client = match opts.client() {
            Ok(c) => c,
            Err(e) => {
                log::error!("{e}");
                std::process::exit(2);
            }
        };
        let mut tour = Tour::new(tall);
        let end = client
            .run_until(&mut tour, async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await;
        match &end {
            Ok(e) => log::info!("session ended: {e:?}"),
            Err(e) => log::error!("session failed: {e}"),
        }
        if tour.bad > 0 || tour.ok == 0 {
            std::process::exit(1);
        }
    });
}
