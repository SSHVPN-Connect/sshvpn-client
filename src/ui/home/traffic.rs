use super::*;

type Rates = [f64; 2];
#[derive(Clone, Copy)]
struct Sample {
    time: Instant,
    bytes: [u64; 2],
}

impl Sample {
    fn rates(self, previous: Self) -> Option<Rates> {
        let seconds = self
            .time
            .checked_duration_since(previous.time)?
            .as_secs_f64();
        if seconds == 0. || seconds > 3. {
            return None;
        }
        Some([
            self.bytes[0].checked_sub(previous.bytes[0])? as f64 / seconds,
            self.bytes[1].checked_sub(previous.bytes[1])? as f64 / seconds,
        ])
    }
}

#[derive(Default)]
pub(super) struct Meter {
    session: Option<Instant>,
    last: Option<Sample>,
    rates: Option<Rates>,
    next: Option<Instant>,
    #[cfg(windows)]
    pending: Option<std::thread::JoinHandle<Option<Sample>>>,
}

impl Meter {
    fn record(&mut self, sample: Option<Sample>) {
        self.rates = self.last.zip(sample).and_then(|(old, new)| new.rates(old));
        self.last = sample;
    }

    pub(super) fn sample(
        &mut self,
        client: &Client,
        session: Option<Instant>,
        ctx: &egui::Context,
    ) -> Option<Rates> {
        if self.session != session {
            *self = Self {
                session,
                ..Default::default()
            };
        }
        let now = Instant::now();
        #[cfg(windows)]
        if let Some(task) = &self.pending {
            if !task.is_finished() {
                ctx.request_repaint_after(Duration::from_millis(50));
                return self.rates.filter(|_| {
                    self.last
                        .is_some_and(|s| s.time.elapsed() < Duration::from_secs(3))
                });
            }
            let result = self.pending.take()?.join().ok().flatten();
            self.record(result);
        }
        if let Some(next) = self.next.filter(|t| *t > now) {
            ctx.request_repaint_after(next - now);
            return self.rates;
        }
        self.next = Some(now + Duration::from_secs(1));
        ctx.request_repaint_after(Duration::from_secs(1));
        if let Some(Connection::Socks(tunnel)) = &client.tunnel {
            self.record(Some(Sample {
                time: now,
                bytes: tunnel.traffic_bytes()?,
            }));
            return self.rates;
        }
        #[cfg(windows)]
        match client.tunnel.as_ref()? {
            Connection::OpenFlux(t) if t.port.is_some() => {
                self.record(Some(Sample {
                    time: now,
                    bytes: t.counts.as_ref()?.bytes(),
                }));
            }
            Connection::Vpn(vpn) => {
                let (rx, tx) = vpn.traffic_bytes();
                self.record(Some(Sample {
                    time: now,
                    bytes: [rx, tx],
                }));
            }
            tunnel => {
                let alias = match tunnel {
                    Connection::Apps(_) => "SSH Tunnel Apps",
                    Connection::OpenFlux(t) if t.port.is_none() => "OpenFlux",
                    Connection::Awg(_) => match client.active_profile.as_ref()?.mode {
                        Mode::Vless => "SSH Tunnel VLESS",
                        Mode::Awg => "SSH Tunnel AWG",
                        _ => return None,
                    },
                    _ => return None,
                };
                // Query drivers outside the paint loop. Never fall back to the default NIC.
                self.pending = std::thread::Builder::new()
                    .spawn(move || adapter_sample(alias))
                    .ok();
                if self.pending.is_none() {
                    self.record(None);
                }
                ctx.request_repaint_after(Duration::from_millis(50));
            }
        }
        #[cfg(target_os = "macos")]
        {
            let bytes = match client.tunnel.as_ref()? {
                Connection::Awg(session) => session.traffic_bytes(),
                Connection::Vpn(vpn) => vpn.0.traffic_bytes(),
                Connection::Socks(_) => unreachable!("SOCKS sampled above"),
            };
            self.record(bytes.map(|bytes| Sample { time: now, bytes }));
        }
        self.rates
    }
}

#[cfg(windows)]
fn adapter_sample(alias: &str) -> Option<Sample> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        ConvertInterfaceAliasToLuid, GetIfEntry2, MIB_IF_ROW2,
    };
    let name: Vec<_> = alias.encode_utf16().chain([0]).collect();
    let mut row = MIB_IF_ROW2::default();
    // SAFETY: name is NUL-terminated and row remains valid for both synchronous calls.
    unsafe {
        if ConvertInterfaceAliasToLuid(name.as_ptr(), &mut row.InterfaceLuid) != 0
            || GetIfEntry2(&mut row) != 0
        {
            return None;
        }
    }
    Some(Sample {
        time: Instant::now(),
        bytes: [row.InOctets, row.OutOctets],
    })
}

pub(super) fn format_rate(bytes: f64, english: bool) -> String {
    let units = if english {
        ["B/s", "KB/s", "MB/s", "GB/s"]
    } else {
        ["Б/с", "КБ/с", "МБ/с", "ГБ/с"]
    };
    let mut value = bytes;
    let mut unit = 0;
    while value >= 999.5 && unit < units.len() - 1 {
        unit += 1;
        value /= 1000.;
    }
    let digits = usize::from(unit > 0 && value < 100.);
    let result = format!("{value:.digits$} {}", units[unit]);
    if english {
        result
    } else {
        result.replace('.', ",")
    }
}

pub(super) fn paint(ui: &mut Ui, center: egui::Pos2, rates: Option<Rates>) {
    let p = ui.painter();
    for (i, label, tint) in [
        (0, local("Загрузка", "Download"), mint()),
        (1, local("Выгрузка", "Upload"), accent()),
    ] {
        let dir = if i == 0 { 1. } else { -1. };
        let pos = center - vec2(dir * 68., 0.);
        let value = rates.map_or_else(|| "—".to_owned(), |r| format_rate(r[i], ENGLISH.get()));
        let arrow = pos - vec2(49., 0.);
        let tip = arrow + vec2(0., dir * 5.);
        let stroke = Stroke::new(1.6_f32, tint);
        p.line_segment([arrow - vec2(0., dir * 5.), tip], stroke);
        for dx in [-4., 4.] {
            p.line_segment([tip, tip + vec2(dx, -dir * 4.)], stroke);
        }
        p.text(
            pos + vec2(9., 0.),
            egui::Align2::CENTER_CENTER,
            value,
            FontId::monospace(13.),
            text_color(),
        );
        ui.interact(
            Rect::from_center_size(pos, vec2(126., 22.)),
            ui.id().with(("speed", i)),
            egui::Sense::hover(),
        )
        .on_hover_text(if rates.is_some() {
            label
        } else {
            local("Нет данных о скорости", "Speed unavailable")
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_directions_and_counter_resets() {
        let time = Instant::now();
        let old = Sample {
            time,
            bytes: [100, 200],
        };
        let new = Sample {
            time: time + Duration::from_millis(1250),
            bytes: [1350, 450],
        };
        assert_eq!(new.rates(old), Some([1000., 200.]));
        assert_eq!(old.rates(old), None);
        assert_eq!(
            Sample {
                bytes: [0, 500],
                ..new
            }
            .rates(old),
            None
        );
        assert_eq!(
            Sample {
                time: time + Duration::from_secs(10),
                ..new
            }
            .rates(old),
            None
        );
    }
    #[test]
    fn speed_units() {
        assert_eq!(format_rate(0., false), "0 Б/с");
        assert_eq!(format_rate(320_000., false), "320 КБ/с");
        assert_eq!(format_rate(12_500_000., false), "12,5 МБ/с");
        assert_eq!(format_rate(999_999., true), "1.0 MB/s");
        assert_eq!(format_rate(2_000_000_000., true), "2.0 GB/s");
    }
}
