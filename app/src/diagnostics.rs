// Only the connection exchange. No print data or list of nearby devices.
use super::*;
use std::time::Instant;

pub struct Diagnostics {
    pub started: Instant,
    pub log: String,
    pub active: bool,
}
impl Diagnostics {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            log: String::new(),
            active: false,
        }
    }
    pub fn begin(&mut self) {
        self.started = Instant::now();
        self.active = true;
        self.log.clear();
        self.record("Поиск принтера");
    }
    pub fn record(&mut self, line: &str) {
        if self.active && self.log.len() < 8192 {
            self.log.push_str(&format!(
                "{:.3}  {}\n",
                self.started.elapsed().as_secs_f32(),
                line
            ));
            #[cfg(not(test))]
            let _ = std::fs::write(storage::data_dir().join("connection.log"), &self.log);
        }
    }
}
pub fn printer_name(name: &str) -> bool {
    let name = name.trim().to_ascii_uppercase();
    let model = name.split(['-', '_', ' ']).next().unwrap_or("");
    matches!(
        model,
        "NIIMBOT"
            | "B1"
            | "B18"
            | "B21"
            | "B21S"
            | "B21PRO"
            | "B3S"
            | "B3"
            | "B32"
            | "B31"
            | "D11"
            | "D110"
            | "D11S"
            | "D110M"
            | "D101"
            | "D11H"
            | "D11PRO"
            | "D11_H"
            | "D110S"
            | "K3"
            | "M2"
            | "M3"
            | "H1S"
    )
}
impl Desk {
    pub fn choose_printer(&mut self, id: String, name: String) {
        self.scanning = false;
        if !self.diag.active {
            self.diag.begin()
        }
        self.diag.record(&format!(
            "Выбран {}",
            name.split(['-', '_']).next().unwrap_or("принтер")
        ));
        self.choose_profile(&name);
        let recognized = printer_name(&name);
        self.driver.connect(name);
        unsafe { connect_radio(CString::new(id).unwrap().as_ptr(), recognized as i32) }
    }
    pub fn choose_profile(&mut self, name: &str) {
        let upper = name.to_ascii_uppercase();
        let upper = upper.strip_prefix("NIIMBOT ").unwrap_or(&upper);
        if upper.starts_with("D11") {
            self.profile = Model::D;
            self.w = 12;
            self.h = 40;
            self.turn = 1;
            self.density = 2;
            self.dirty = true
        } else if upper.starts_with("B21") {
            self.profile = Model::B21
        } else if upper.starts_with("B1") {
            self.profile = Model::B1
        }
    }
    pub fn advance_probe(&mut self, c: &Context) {
        let Some(start) = self.probe else { return };
        if start.elapsed() >= Duration::from_secs(36) {
            self.diag.record("Время диагностики истекло");
            unsafe { stop_radio() }
            std::process::exit(0);
        }
        c.request_repaint_after(Duration::from_millis(50));
        if self.scanning || self.driver.busy {
            return;
        }
        if self.diag.active && self.driver.name.is_empty() && self.bluetooth_block.is_none() {
            let printers: Vec<_> = self
                .driver
                .devices
                .iter()
                .filter(|(_, name)| printer_name(name))
                .cloned()
                .collect();
            if let [(id, name)] = printers.as_slice() {
                self.choose_printer(id.clone(), name.clone());
                return;
            }
            self.diag
                .record(&format!("Подходящих принтеров: {}", printers.len()));
        }
        self.diag.record(&self.driver.message);
        unsafe { stop_radio() }
        std::process::exit(0);
    }
}
