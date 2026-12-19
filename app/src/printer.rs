use image::GrayImage;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    B1,
    B21,
    D,
    V3,
}
impl Model {
    pub fn name(self) -> &'static str {
        match self {
            Self::B1 => "B1",
            Self::B21 => "B21 · V1",
            Self::D => "D11 / D110",
            Self::V3 => "V3 · 203 dpi",
        }
    }
    pub fn head(self) -> usize {
        if self == Self::D {
            96
        } else {
            384
        }
    }
}
pub fn frame(cmd: u8, data: &[u8]) -> Vec<u8> {
    assert!(data.len() <= 255);
    let mut v = vec![0x55, 0x55, cmd, data.len() as u8];
    v.extend(data);
    let check = v[2..].iter().fold(0, |s, b| s ^ b);
    v.extend([check, 170, 170]);
    if cmd == 193 {
        v.insert(0, 3)
    }
    v
}
// A notification may start in the middle of a packet, or contain several.
// A truncated earlier header must not hide a later complete, checksummed reply.
pub fn read(buf: &mut Vec<u8>) -> Option<(u8, Vec<u8>)> {
    let mut keep = buf.len() - usize::from(buf.last() == Some(&0x55));
    for (pos, header) in buf.windows(2).enumerate() {
        if header != [0x55, 0x55] {
            continue;
        }
        let rest = &buf[pos..];
        if rest.len() < 4 {
            keep = keep.min(pos);
            break;
        }
        let n = rest[3] as usize + 7;
        if rest.len() < n {
            keep = keep.min(pos);
            continue;
        }
        if rest[n - 2..n] == [170, 170] && rest[2..n - 2].iter().fold(0, |s, b| s ^ b) == 0 {
            let msg = (rest[2], rest[4..n - 3].to_vec());
            buf.drain(..pos + n);
            return Some(msg);
        }
    }
    buf.drain(..keep);
    None
}
fn row(idx: u16, line: &[u8], head: usize) -> Vec<u8> {
    let mut data = idx.to_be_bytes().to_vec();
    if line.iter().all(|v| *v == 255) {
        data.push(1);
        return frame(0x84, &data);
    }
    let mut counts = [0u8; 3];
    let mut bits = Vec::new();
    for (i, p) in line.chunks(8).enumerate() {
        let mut b = 0u8;
        for (j, v) in p.iter().enumerate() {
            if *v == 0 {
                b |= 128 >> j
            }
        }
        counts[i / (head / 24)] += b.count_ones() as u8;
        bits.push(b)
    }
    data.extend(counts);
    data.push(1);
    data.extend(bits);
    frame(0x85, &data)
}
fn job(pic: &GrayImage, m: Model, density: u8, media: u8, qty: u16) -> VecDeque<Vec<u8>> {
    let (w, h) = pic.dimensions();
    assert!(w as usize <= m.head() && w % 8 == 0 && h <= 65535);
    let [hi, lo] = qty.to_be_bytes();
    let long = [hi, lo, 0, 0, 0, 0, 0];
    let short = [hi, lo];
    let mut q = VecDeque::from([
        frame(0x21, &[density]),
        frame(0x23, &[media]),
        frame(
            1,
            match m {
                Model::B1 => &long,
                Model::V3 => &short,
                _ => &[1],
            },
        ),
    ]);
    if m == Model::D {
        q.push_back(frame(0x20, &[1]))
    }
    for _ in 0..if m == Model::B21 { qty } else { 1 } {
        q.push_back(frame(3, &[1]));
        let mut size = (h as u16).to_be_bytes().to_vec();
        size.extend((w as u16).to_be_bytes());
        if matches!(m, Model::B1 | Model::V3) {
            size.extend([hi, lo])
        }
        q.push_back(frame(0x13, &size));
        if m == Model::D {
            q.push_back(frame(0x15, &[hi, lo]))
        }
        for (i, l) in pic.as_raw().chunks(w as usize).enumerate() {
            q.push_back(row(i as u16, l, m.head()));
            if m == Model::B21 && (i + 1) % 200 == 0 {
                let [a, b] = ((i + 1) as u16).to_be_bytes();
                q.push_back(frame(0x86, &[a, b, 1]))
            }
        }
        q.push_back(frame(0xe3, &[1]));
    }
    if m != Model::B21 {
        q.push_back(frame(0xa3, &[1]))
    }
    q.push_back(frame(0xf3, &[1]));
    q
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Handshake {
    Idle,
    Discover,
    Prefixed,
    Plain,
    Model,
    Status,
}
pub struct Driver {
    handshake: Handshake,
    received: bool,
    pub devices: Vec<(String, String)>,
    pub connected: bool,
    pub busy: bool,
    pub name: String,
    pub message: String,
    q: VecDeque<Vec<u8>>,
    buf: Vec<u8>,
    wait: u8,
    due: Instant,
    deadline: Instant,
    total: usize,
    qty: u16,
}
impl Default for Driver {
    fn default() -> Self {
        Self {
            devices: vec![],
            handshake: Handshake::Idle,
            received: false,
            connected: false,
            busy: false,
            name: String::new(),
            message: String::new(),
            q: VecDeque::new(),
            buf: vec![],
            wait: 0,
            due: Instant::now(),
            deadline: Instant::now(),
            total: 0,
            qty: 0,
        }
    }
}
impl Driver {
    pub fn reset(&mut self, reason: &str) {
        self.handshake = Handshake::Idle;
        self.received = false;
        self.q.clear();
        self.wait = 0;
        self.buf.clear();
        self.busy = false;
        self.connected = false;
        self.message = reason.into()
    }
    pub fn connect(&mut self, name: String) {
        self.reset("Подключаемся…");
        self.handshake = Handshake::Discover;
        self.name = name;
        self.busy = true;
        self.deadline = Instant::now() + Duration::from_secs(18)
    }
    pub fn ready(&mut self) {
        if self.handshake != Handshake::Discover {
            return;
        }
        self.handshake = Handshake::Prefixed;
        self.buf.clear();
        self.q.push_back(frame(0xc1, &[1]));
        self.message = "Проверяем связь…".into();
        self.due = Instant::now();
        self.deadline = self.due + Duration::from_secs(12);
    }
    fn next_probe(&mut self) {
        let (step, pkt, label) = match self.handshake {
            Handshake::Prefixed => (
                Handshake::Plain,
                frame(0xc1, &[1])[1..].to_vec(),
                "Повторяем запрос подключения…",
            ),
            Handshake::Plain => (
                Handshake::Model,
                frame(0x40, &[8]),
                "Запрашиваем модель принтера…",
            ),
            Handshake::Model => (
                Handshake::Status,
                frame(0xdc, &[2]),
                "Запрашиваем состояние принтера…",
            ),
            _ => {
                self.connection_timeout();
                return;
            }
        };
        self.handshake = step;
        self.message = label.into();
        self.q.push_back(pkt);
        self.wait = 0;
        self.due = Instant::now();
    }
    fn connection_timeout(&mut self) {
        let reason=match self.handshake {
            Handshake::Discover=>"Не удалось открыть канал ответов Bluetooth. Закройте другие программы печати и повторите поиск.",
            _ if self.received=>"Принтер передал данные, но не подтвердил связь. Откройте журнал подключения.",
            _ if self.wait==0=>"Канал открыт, но запрос не удалось отправить.",
            _=>"Канал открыт, но принтер не ответил на запросы. Откройте журнал подключения.",
        };
        self.reset(reason)
    }
    fn connected(&mut self) {
        self.buf.clear();
        self.wait = 0;
        self.handshake = Handshake::Idle;
        self.q.clear();
        self.connected = true;
        self.busy = false;
        self.message = "Принтер подключён".into();
    }
    pub fn start(&mut self, pic: &GrayImage, m: Model, d: u8, media: u8, n: u16) {
        if !self.connected || self.busy {
            return;
        }
        self.q = job(pic, m, d, media, n);
        self.total = self.q.len();
        self.qty = n;
        self.busy = true;
        self.message = "Передача…".into();
        self.due = Instant::now();
        self.deadline = self.due + Duration::from_secs(90 + n as u64 * 25)
    }
    pub fn input(&mut self, bytes: &[u8]) {
        if !self.busy {
            return;
        }
        if self.handshake != Handshake::Idle && self.wait != 0 && !bytes.is_empty() {
            self.received = true;
        }
        self.buf.extend(bytes);
        while let Some((id, p)) = read(&mut self.buf) {
            if id == 0xdb {
                self.reset(&format!(
                    "Ошибка принтера {:?}. Проверьте крышку и ленту.",
                    p.first().copied().unwrap_or(0)
                ));
                return;
            }
            if self.handshake != Handshake::Idle && self.wait != 0 {
                // A late C2 is still meaningful during a read-only fallback.
                match (id, p.as_slice()) {
                    (0xc2, [1..=3, ..]) => {
                        self.connected();
                        return;
                    }
                    (0xc2, [0, ..]) => {
                        self.reset("Принтер отклонил подключение.");
                        return;
                    }
                    (0xc2, [90, ..]) => {
                        self.reset("Принтер сообщил об ошибке прошивки.");
                        return;
                    }
                    (0x48, [a, b, ..])
                        if (*a != 0 || *b != 0)
                            && matches!(self.handshake, Handshake::Model | Handshake::Status) =>
                    {
                        self.connected();
                        return;
                    }
                    (0xde, [_, _, ..]) if self.handshake == Handshake::Status => {
                        self.connected();
                        return;
                    }
                    (0x00, _) => {
                        self.next_probe();
                        return;
                    }
                    _ => continue,
                }
            }
            if id != self.wait || self.wait == 0 {
                continue;
            }
            self.wait = 0;
            // The reply deadline is no longer a transmission delay once
            // the expected packet has arrived. Status polls set their own delay.
            self.due = Instant::now();
            let first = p.first().copied().unwrap_or(0);
            match id {
                0xb3 if p.len() >= 2 => {
                    if u16::from_be_bytes([p[0], p[1]]) < self.qty {
                        self.q.push_front(frame(0xa3, &[1]));
                        self.due = Instant::now() + Duration::from_millis(350);
                        self.message = "Ждём завершения печати…".into()
                    }
                }
                0xf4 if first == 0 && !p.is_empty() => {
                    self.q.push_front(frame(0xf3, &[1]));
                    self.due = Instant::now() + Duration::from_millis(400)
                }
                0xf4 if first == 1 => {
                    self.busy = false;
                    self.message = "Принтер подтвердил завершение".into()
                }
                0xb3 | 0xf4 => self.reset("Неизвестный ответ. Проверьте профиль."),
                _ if first == 0 => self.reset("Команда отклонена. Проверьте ленту и профиль."),
                _ => (),
            }
        }
    }
    pub fn tick(&mut self, send: impl FnOnce(&[u8]) -> bool) {
        let now = Instant::now();
        if !self.busy {
            return;
        }
        if self.handshake != Handshake::Idle {
            if now >= self.deadline {
                self.connection_timeout();
                return;
            }
            if self.wait != 0 && now >= self.due {
                self.next_probe();
                self.due = now;
            }
        } else if now >= self.deadline || (self.wait != 0 && now >= self.due) {
            self.reset("Нет ответа. Проверьте принтер и подключитесь снова.");
            return;
        }
        if self.wait != 0 || now < self.due {
            return;
        }
        if let Some(pkt) = self.q.front() {
            if !send(pkt) {
                return;
            }
            self.wait = match pkt[2] {
                0x55 | 0xc1 => 0xc2,
                0x40 => 0x48,
                0xdc => 0xde,
                0x21 => 0x31,
                0x23 => 0x33,
                1 => 2,
                3 => 4,
                0x20 => 0x30,
                0x13 => 0x14,
                0x15 => 0x16,
                0xe3 => 0xe4,
                0xf3 => 0xf4,
                0xa3 => 0xb3,
                _ => 0,
            };
            self.due = now
                + Duration::from_millis(if self.handshake != Handshake::Idle {
                    2000
                } else if self.wait == 0 {
                    10
                } else {
                    8000
                });
            self.q.pop_front();
            if self.connected {
                self.message = format!(
                    "Передача  {} %",
                    100 * (self.total - self.q.len()) / self.total
                )
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn probing() -> Driver {
        let mut d = Driver::default();
        d.connect("B1".into());
        d.ready();
        d
    }
    fn advance(d: &mut Driver) -> Vec<u8> {
        let mut sent = vec![];
        d.due = Instant::now();
        d.tick(|pkt| {
            sent.extend_from_slice(pkt);
            true
        });
        sent
    }
    #[test]
    fn verify_model_when_first_packet_is_lost() {
        let mut d = probing();
        assert_eq!(advance(&mut d), frame(193, &[1]));
        assert_eq!(advance(&mut d), frame(193, &[1])[1..]);
        assert_eq!(advance(&mut d), frame(0x40, &[8]));
        d.input(&[85, 85, 0xaa, 255, 1, 85, 85, 0x48, 2, 16]);
        assert!(!d.connected);
        d.input(&[0, 0x5a, 170, 170]);
        assert!(d.connected && !d.busy);
        assert!(advance(&mut d).is_empty());
    }
    #[test]
    fn only_a_valid_reply_establishes_a_connection() {
        let mut d = probing();
        for _ in 0..3 {
            advance(&mut d);
        }
        assert_eq!(advance(&mut d), frame(0xdc, &[2]));
        d.input(&[85, 85, 0xde, 2, 0, 1, 0, 170, 170]);
        assert!(!d.connected);
        d.input(&frame(0xde, &[0, 1, 0, 1]));
        assert!(d.connected);
        let mut silent = probing();
        for _ in 0..5 {
            advance(&mut silent);
        }
        assert!(!silent.connected && !silent.busy);
        assert!(silent.message.contains("не ответил"));
    }
    #[test]
    fn refuse_disconnect_and_accept_late_ack() {
        let mut d = probing();
        advance(&mut d);
        d.input(&frame(194, &[0]));
        assert!(!d.busy && !d.connected);
        assert!(advance(&mut d).is_empty());
        let mut d = probing();
        for _ in 0..3 {
            advance(&mut d);
        }
        d.input(&frame(194, &[3]));
        assert!(d.connected);
    }
    #[test]
    fn stream() {
        let mut b = vec![9, 1, 5, 85, 85, 193, 1];
        assert_eq!(read(&mut b), None);
        b.extend([1, 193, 170, 170]);
        assert_eq!(read(&mut b), Some((193, vec![1])));
        let mut bad = frame(3, &[1]);
        bad[5] ^= 1;
        bad.extend(frame(4, &[1]));
        assert_eq!(read(&mut bad), Some((4, vec![1])));
    }
    #[test]
    fn packing() {
        assert_eq!(frame(0xc1, &[1]), [3, 85, 85, 193, 1, 1, 193, 170, 170]);
        let mut line = [255; 384];
        for i in [0, 7, 130, 383] {
            line[i] = 0
        }
        let data = row(260, &line, 384);
        assert_eq!(&data[4..11], &[1, 4, 2, 1, 1, 1, 129]);
        assert_eq!(data[57], 1);
        assert_eq!(row(0, &[255; 96], 96), frame(132, &[0, 0, 1]));
    }
    #[test]
    fn profiles() {
        for m in [Model::D, Model::B1, Model::B21, Model::V3] {
            let mut d = Driver::default();
            d.connect("test".into());
            d.ready();
            d.tick(|_| true);
            d.input(&frame(0xc2, &[1]));
            assert!(d.connected);
            d.start(&GrayImage::new(96, 201), m, 2, 1, 2);
            for _ in 0..500 {
                d.due = Instant::now();
                d.tick(|_| true);
                if d.wait != 0 {
                    d.input(&frame(d.wait, if d.wait == 0xb3 { &[0, 2] } else { &[1] }))
                }
                if !d.busy {
                    break;
                }
            }
            assert!(d.connected && !d.busy && d.q.is_empty())
        }
    }
}
