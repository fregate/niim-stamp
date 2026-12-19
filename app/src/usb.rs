use std::{
    ffi::{c_char, c_void, CStr},
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    time::{Duration, Instant},
};

extern "C" {
    fn usb_ports(
        context: *mut c_void,
        visit: unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char),
    ) -> i32;
    fn usb_configure(fd: i32) -> i32;
}
#[derive(Clone, Debug)]
pub struct Port {
    pub path: String,
    pub name: String,
}
impl Port {
    pub fn label(&self) -> String {
        let short = self.path.trim_start_matches("/dev/cu.");
        if self.name.is_empty() {
            format!("USB · {short}")
        } else {
            format!("{} · {short}", self.name)
        }
    }
}
#[derive(Default)]
pub struct Usb {
    pub selected: bool,
    pub link: Option<Serial>,
    pub ports: Vec<Port>,
    pub printer_visible: bool,
    pub scan_failed: bool,
    next: Option<Instant>,
}
// usb_ports calls this synchronously for each entry, retaining no references.
unsafe extern "C" fn collect(context: *mut c_void, path: *const c_char, name: *const c_char) {
    let usb = &mut *context.cast::<Usb>();
    let path = CStr::from_ptr(path).to_string_lossy();
    if path.is_empty() {
        usb.printer_visible = true;
        return;
    }
    if path.starts_with("/dev/cu.") && !path[5..].contains('/') {
        usb.ports.push(Port {
            path: path.into_owned(),
            name: CStr::from_ptr(name).to_string_lossy().into_owned(),
        });
    }
}
impl Usb {
    pub fn refresh(&mut self, force: bool) {
        if !force && self.next.is_some_and(|t| t > Instant::now()) {
            return;
        }
        self.next = Some(Instant::now() + Duration::from_secs(1));
        self.printer_visible = false;
        self.ports.clear();
        self.scan_failed = unsafe { usb_ports((self as *mut Self).cast(), collect) } < 0;
        self.ports.sort_by(|a, b| a.path.cmp(&b.path));
    }
    pub fn open(&mut self, port: &Port) -> io::Result<()> {
        self.refresh(true);
        if !self
            .ports
            .iter()
            .any(|entry| entry.path == port.path && entry.name == port.name)
        {
            return Err(io::ErrorKind::NotFound.into());
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_NOFOLLOW)
            .open(&port.path)?;
        self.link = Some(Serial::configured(file)?);
        Ok(())
    }
}
pub struct Serial {
    file: File,
    offset: usize,
}
impl Serial {
    fn configured(file: File) -> io::Result<Self> {
        if unsafe { usb_configure(file.as_raw_fd()) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { file, offset: 0 })
    }
    // Driver::tick retains the same packet until the entire write succeeds.
    pub fn send(&mut self, pkt: &[u8]) -> io::Result<bool> {
        match self.file.write(&pkt[self.offset..]) {
            Ok(0) => Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => {
                self.offset += n;
                if self.offset == pkt.len() {
                    self.offset = 0;
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }
    pub fn receive(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut fd = libc::pollfd {
            fd: self.file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        if unsafe { libc::poll(&mut fd, 1, 0) } < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                return Ok(0);
            }
            return Err(e);
        }
        if fd.revents & (libc::POLLNVAL | libc::POLLERR | libc::POLLHUP) != 0 {
            return Err(io::ErrorKind::NotConnected.into());
        }
        if fd.revents & libc::POLLIN == 0 {
            return Ok(0);
        }
        match self.file.read(buf) {
            Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                Ok(0)
            }
            result => result,
        }
    }
}
impl super::Desk {
    pub fn disconnect(&mut self, reason: &str) {
        self.usb.link = None;
        if !self.usb.selected {
            unsafe { super::stop_radio() }
        }
        self.driver.reset(reason);
        self.scanning = false;
        self.diag.active = false;
    }
    pub fn use_usb(&mut self, selected: bool) {
        if selected == self.usb.selected || self.driver.busy || self.driver.connected {
            return;
        }
        self.disconnect("");
        self.driver.devices.clear();
        self.diag.log.clear();
        self.usb.selected = selected;
        if selected {
            self.usb.refresh(true)
        }
    }
    pub fn choose_usb(&mut self, port: Port) {
        self.diag.begin();
        self.diag.record("USB · 230400 · 8N1");
        match self.usb.open(&port) {
            Ok(()) => {
                self.choose_profile(&port.name);
                self.driver.connect(port.label());
                self.driver.ready();
            }
            Err(e) => {
                let reason=match e.kind(){
                    io::ErrorKind::NotFound=>"Порт исчез. Проверьте подключение кабеля.",
                    io::ErrorKind::PermissionDenied=>"macOS не разрешила открыть порт USB.",
                    _ if e.raw_os_error()==Some(libc::EBUSY)=>"Порт USB занят. Закройте другие программы печати.",
                    _=>"Не удалось открыть порт USB. Проверьте кабель и закройте другие программы печати.",
                };
                self.diag.record(&format!("{reason} ({e})"));
                self.disconnect(reason);
            }
        }
    }
    pub fn usb_error(&mut self, error: io::Error) {
        self.diag.record(&format!("USB · {error}"));
        self.disconnect("Связь по USB прервана. Проверьте кабель и выберите порт снова.");
        self.dialog = super::Popup::Printer;
        self.usb.refresh(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::printer::{frame, Driver};
    use std::os::fd::FromRawFd;
    #[test]
    fn detect_without_opening_devices() {
        let mut usb = Usb::default();
        usb.refresh(true);
        assert!(usb.link.is_none());
        assert!(!usb.scan_failed);
        assert!(usb
            .ports
            .iter()
            .all(|p| p.path.starts_with("/dev/cu.") && !p.path.contains("Bluetooth")));
        eprintln!(
            "USB serial ports: {}. Printer detected: {}",
            usb.ports.len(),
            usb.printer_visible
        );
    }
    #[test]
    fn virtual_port_handshake_print_disconnect() {
        let (mut master, mut slave) = (-1, -1);
        let result = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(result, 0, "{}", io::Error::last_os_error());
        let mut peer = unsafe { File::from_raw_fd(master) };
        let dev = unsafe { File::from_raw_fd(slave) };
        for fd in [master, slave] {
            assert_ne!(
                unsafe { libc::fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK) },
                -1
            );
        }
        let mut port = Serial::configured(dev).unwrap();
        let mut driver = Driver::default();
        driver.connect("USB".into());
        driver.ready();
        let mut buf = [0; 512];
        assert_eq!(port.receive(&mut buf).unwrap(), 0);
        let mut replies = vec![];
        let mut ack = |driver: &mut Driver, cmd: u8, answer: u8, payload: &[u8]| {
            let until = Instant::now() + Duration::from_secs(2);
            let mut sent = false;
            while !sent && Instant::now() < until {
                driver.tick(|pkt| {
                    sent = port.send(pkt).unwrap();
                    sent
                });
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!(sent, "timeout sending {cmd:02x} ({})", driver.message);
            let n = peer.read(&mut buf).unwrap();
            assert_eq!(crate::printer::read(&mut buf[..n].to_vec()).unwrap().0, cmd);
            assert_eq!(buf[if cmd == 193 { 3 } else { 2 }], cmd);
            if answer == 0 {
                return;
            }
            let reply = frame(answer, payload);
            for chunk in reply.chunks(3) {
                peer.write_all(chunk).unwrap();
                let mut count = 0;
                while count < chunk.len() && Instant::now() < until {
                    let n = port.receive(&mut buf).unwrap();
                    if n != 0 {
                        driver.input(&buf[..n]);
                        count += n;
                    } else {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
                assert_eq!(count, chunk.len());
            }
            replies.push(answer);
        };
        ack(&mut driver, 193, 194, &[1]);
        assert!(driver.connected && !driver.busy);
        driver.start(
            &image::GrayImage::new(8, 1),
            crate::printer::Model::B1,
            2,
            1,
            1,
        );
        for (cmd, answer) in [
            (0x21, 0x31),
            (0x23, 0x33),
            (1, 2),
            (3, 4),
            (0x13, 0x14),
            (0x85, 0),
            (0xe3, 0xe4),
            (0xa3, 0xb3),
            (0xf3, 0xf4),
        ] {
            ack(
                &mut driver,
                cmd,
                answer,
                if cmd == 0xa3 { &[0, 1] } else { &[1] },
            );
        }
        assert!(driver.connected && !driver.busy);
        assert_eq!(replies.len(), 9);
        drop(peer);
        assert!(port.receive(&mut buf).is_err());
    }
}
