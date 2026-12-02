use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bytes::{BufMut, Bytes, BytesMut};
use ghast_protocol::codec::{McWrite, Reader};
use ghast_protocol::{FrameDecoder, FrameEncoder, PacketSet, RawPacket, Version, versions};

struct Join {
    tcp: TcpStream,
    dec: FrameDecoder,
    enc: FrameEncoder,
    protocol: i32,
    received: BTreeMap<String, usize>,
    failures: BTreeMap<String, usize>,
}

impl Join {
    fn send<S: PacketSet>(&mut self, name: &str, body: BytesMut) {
        let id = (0..256)
            .find(|&id| S::name_of(id) == Some(name))
            .unwrap_or_else(|| panic!("no serverbound packet {name}"));
        let raw = RawPacket::new(id, body.freeze());
        if let Err(e) = S::decode_raw(&raw) {
            *self
                .failures
                .entry(format!("sent {name}: {e}"))
                .or_default() += 1;
        }
        self.enc.write_raw(&raw).expect("frame");
        let out = self.enc.take();
        self.tcp.write_all(&out).expect("write");
    }

    fn recv(&mut self) -> Option<RawPacket> {
        loop {
            if let Some(p) = self.dec.next_packet().expect("frame") {
                return Some(p);
            }
            let mut buf = [0u8; 65536];
            match self.tcp.read(&mut buf) {
                Ok(0) => return None,
                Ok(n) => self.dec.push(&buf[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    return Some(RawPacket::new(-1, Bytes::new()));
                }
                Err(e) => panic!("read: {e}"),
            }
        }
    }

    fn decode<S: PacketSet>(&mut self, state: &str, raw: &RawPacket) -> &'static str {
        let name = S::name_of(raw.id).unwrap_or("unknown");
        let key = format!("{state} {name} {:#04x}", raw.id);
        let failure = match S::decode_raw(raw) {
            Ok(p) => {
                let mut again = BytesMut::new();
                match p.encode_body(&mut again) {
                    Ok(()) if again[..] == raw.body[..] => None,
                    Ok(()) => Some("bytes changed".to_string()),
                    Err(e) => Some(e.to_string()),
                }
            }
            Err(e) => Some(e.to_string()),
        };
        if let Some(failure) = failure {
            if let Some(dir) = std::env::var_os("JOIN_DUMP") {
                let file = format!("{}-{}.bin", self.protocol, key.replace(' ', "-"));
                std::fs::write(std::path::Path::new(&dir).join(file), &raw.body).expect("dump");
            }
            *self
                .failures
                .entry(format!("{key}: {failure}"))
                .or_default() += 1;
        }
        *self.received.entry(key).or_default() += 1;
        name
    }
}

fn login_start(protocol: i32, name: &str) -> BytesMut {
    let mut w = BytesMut::new();
    w.put_string(name).unwrap();
    match protocol {
        ..759 => {}
        759 | 761..764 => w.put_bool(false),
        760 => w.put_slice(&[0, 0]),
        _ => w.put_uuid(&ghast_protocol::types::Uuid::nil()),
    }
    w
}

fn chat(protocol: i32, text: &str) -> (&'static str, BytesMut) {
    let mut w = BytesMut::new();
    w.put_string(text).unwrap();
    if protocol < 759 {
        return ("chat", w);
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    w.put_i64(now.as_millis() as i64);
    w.put_i64(0);
    match protocol {
        759 => w.put_slice(&[0, 0]),
        760 => w.put_slice(&[0, 0, 0, 0]),
        ..770 => w.put_slice(&[0, 0, 0, 0, 0]),
        _ => w.put_slice(&[0, 0, 0, 0, 0, 0]),
    }
    ("chat_message", w)
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn join<V: Version>(addr: &str, protocol: i32, name: &str, seconds: u64) -> bool {
    let tcp = TcpStream::connect(addr).expect("connect");
    tcp.set_nodelay(true).unwrap();
    tcp.set_read_timeout(Some(Duration::from_millis(50)))
        .unwrap();
    let mut c = Join {
        tcp,
        dec: FrameDecoder::new(),
        enc: FrameEncoder::new(),
        protocol,
        received: BTreeMap::new(),
        failures: BTreeMap::new(),
    };
    let (host, port) = addr.rsplit_once(':').expect("host:port");
    let mut w = BytesMut::new();
    w.put_varint(protocol);
    w.put_string(host).unwrap();
    w.put_u16(port.parse().expect("port"));
    w.put_varint(2);
    c.send::<V::HandshakingServerbound>("set_protocol", w);
    c.send::<V::LoginServerbound>("login_start", login_start(protocol, name));

    let line = format!("ghast join {protocol}");
    let mut state = "login";
    let mut play_since: Option<Instant> = None;
    let mut keep_alives = 0;
    let mut said = false;
    let mut heard: Option<&'static str> = None;
    let mut end = "time is up".to_string();
    let start = Instant::now();
    loop {
        if play_since.is_some_and(|t| t.elapsed() > Duration::from_secs(seconds)) {
            break;
        }
        if play_since.is_none() && start.elapsed() > Duration::from_secs(60) {
            end = format!("still in {state} after 60 s");
            break;
        }
        if !said && play_since.is_some_and(|t| t.elapsed() > Duration::from_secs(3)) {
            let (packet, body) = chat(protocol, &line);
            c.send::<V::PlayServerbound>(packet, body);
            said = true;
        }
        let Some(raw) = c.recv() else {
            end = "the server closed the connection".into();
            break;
        };
        if raw.id == -1 {
            continue;
        }
        match state {
            "login" => match c.decode::<V::LoginClientbound>(state, &raw) {
                "compress" => {
                    let threshold = Reader::new(&raw.body).read_varint().expect("threshold");
                    c.dec.set_compression(threshold);
                    c.enc.set_compression(threshold);
                }
                "success" if V::INFO.configuration => {
                    c.send::<V::LoginServerbound>("login_acknowledged", BytesMut::new());
                    state = "configuration";
                }
                "success" => {
                    state = "play";
                    play_since = Some(Instant::now());
                }
                "disconnect" | "encryption_begin" => {
                    end = format!("login ended with {:?}", String::from_utf8_lossy(&raw.body));
                    break;
                }
                _ => {}
            },
            "configuration" => match c.decode::<V::ConfigurationClientbound>(state, &raw) {
                "select_known_packs" => {
                    c.send::<V::ConfigurationServerbound>(
                        "select_known_packs",
                        BytesMut::from(&[0u8][..]),
                    );
                }
                "keep_alive" => {
                    c.send::<V::ConfigurationServerbound>("keep_alive", raw.body[..].into());
                }
                "ping" => c.send::<V::ConfigurationServerbound>("pong", raw.body[..].into()),
                "finish_configuration" => {
                    c.send::<V::ConfigurationServerbound>("finish_configuration", BytesMut::new());
                    state = "play";
                    play_since = Some(Instant::now());
                }
                "disconnect" => {
                    end = format!("kicked: {:?}", String::from_utf8_lossy(&raw.body));
                    break;
                }
                _ => {}
            },
            _ => {
                let packet = c.decode::<V::PlayClientbound>(state, &raw);
                if contains(&raw.body, line.as_bytes()) {
                    heard = Some(packet);
                }
                match packet {
                    "keep_alive" => {
                        keep_alives += 1;
                        c.send::<V::PlayServerbound>("keep_alive", raw.body[..].into());
                    }
                    "ping" => c.send::<V::PlayServerbound>("pong", raw.body[..].into()),
                    "transaction" => {
                        let mut body = BytesMut::from(&raw.body[..3]);
                        body.put_bool(true);
                        c.send::<V::PlayServerbound>("transaction", body);
                    }
                    "chunk_batch_finished" => {
                        let mut body = BytesMut::new();
                        body.put_f32(20.0);
                        c.send::<V::PlayServerbound>("chunk_batch_received", body);
                    }
                    "kick_disconnect" => {
                        end = format!("kicked: {:?}", String::from_utf8_lossy(&raw.body));
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    let packets: usize = c.received.values().sum();
    println!(
        "protocol {protocol} with {} ({}): {end}; {packets} packets of {} kinds, {keep_alives} keep-alives answered, chat {}",
        V::INFO.module,
        V::NAME,
        c.received.len(),
        heard.map_or("not read back".to_string(), |p| format!("read back in {p}")),
    );
    for (key, n) in &c.received {
        println!("  {n:>6} {key}");
    }
    for (failure, n) in &c.failures {
        println!("FAILED {n} x {failure}");
    }
    end == "time is up" && c.failures.is_empty() && keep_alives > 0 && heard.is_some()
}

macro_rules! modules {
    ($($feature:literal $module:ident $marker:ident),* $(,)?) => {
        fn join_with(module: &str, addr: &str, protocol: i32, name: &str, seconds: u64) -> Option<bool> {
            match module {
                $(
                    #[cfg(feature = $feature)]
                    stringify!($module) => {
                        Some(join::<ghast_protocol::$module::$marker>(addr, protocol, name, seconds))
                    }
                )*
                _ => None,
            }
        }
    };
}

modules!(
    "v1_8" v1_8 V1_8,
    "v1_12_2" v1_12_1 V1_12_1,
    "v1_12_2" v1_12_2 V1_12_2,
    "v1_16_5" v1_16_5 V1_16_5,
    "v1_12" v1_12 V1_12,
    "v1_16_1" v1_16_1 V1_16_1,
    "v1_9" v1_9 V1_9,
    "v1_9_2" v1_9_2 V1_9_2,
    "v1_9_4" v1_9_4 V1_9_4,
    "v1_10" v1_10 V1_10,
    "v1_11_2" v1_11_2 V1_11_2,
    "v1_13" v1_13 V1_13,
    "v1_13_1" v1_13_1 V1_13_1,
    "v1_13_2" v1_13_2 V1_13_2,
    "v1_14_1" v1_14_1 V1_14_1,
    "v1_14_3" v1_14_3 V1_14_3,
    "v1_14_4" v1_14_4 V1_14_4,
    "v1_15_2" v1_15_2 V1_15_2,
    "v1_17" v1_17 V1_17,
    "v1_17_1" v1_17_1 V1_17_1,
    "v1_18_1" v1_18_1 V1_18_1,
    "v1_18_2" v1_18_2 V1_18_2,
    "v1_19" v1_19 V1_19,
    "v1_19_2" v1_19_2 V1_19_2,
    "v1_19_3" v1_19_3 V1_19_3,
    "v1_19_4" v1_19_4 V1_19_4,
    "v1_20_1" v1_20_1 V1_20_1,
    "v1_20_2" v1_20_2 V1_20_2,
    "v1_20_4" v1_20_4 V1_20_4,
    "v1_20_6" v1_20_6 V1_20_6,
    "v1_21_1" v1_21_1 V1_21_1,
    "v1_21_3" v1_21_3 V1_21_3,
    "v1_21_4" v1_21_4 V1_21_4,
    "v1_21_5" v1_21_5 V1_21_5,
    "v1_21_8" v1_21_8 V1_21_8,
    "v1_21_10" v1_21_10 V1_21_10,
    "v1_21_11" v1_21_11 V1_21_11,
    "v26_1" v26_1 V26_1,
    "v26_2" v26_2 V26_2,
    "v26_3" v26_3 V26_3,
);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [addr, version, rest @ ..] = &args[..] else {
        eprintln!("usage: join <host:port> <protocol number or game version> [name] [seconds]");
        std::process::exit(2);
    };
    let name = rest.first().map_or("GhastJoin", String::as_str);
    let seconds = rest.get(1).map_or(30, |s| s.parse().expect("seconds"));
    let row = match version.parse() {
        Ok(protocol) => versions::by_protocol(protocol),
        Err(_) => versions::by_game_version(version),
    }
    .unwrap_or_else(|| panic!("{version} is not in the version table"));
    let Some(ok) = join_with(row.module, addr, row.protocol, name, seconds) else {
        eprintln!(
            "module {} is not compiled in (feature {})",
            row.module, row.feature
        );
        std::process::exit(2);
    };
    if !ok {
        std::process::exit(1);
    }
}
