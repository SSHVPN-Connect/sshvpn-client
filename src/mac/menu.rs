use super::{Connection, Desktop, Mode, ENGLISH};
use eframe::egui;
use serde_json::json;
use std::sync::OnceLock;

static WAKE: OnceLock<egui::Context> = OnceLock::new();
#[no_mangle]
pub extern "C" fn ssh_menu_wake() {
    if let Some(ctx) = WAKE.get() {
        ctx.request_repaint();
    }
}
extern "C" {
    fn ssh_menu_sync(data: *const u8, len: usize, node: *mut i32) -> i32;
    fn ssh_menu_needs_stats(seconds: u64) -> bool;
    fn ssh_menu_stats(seconds: u64, down: *const u8, up: *const u8);
    fn ssh_menu_hide();
    pub(super) fn ssh_menu_reveal_error();
    fn ssh_menu_open();
}

pub(super) fn hide() {
    unsafe {
        ssh_menu_hide();
    }
}

fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::SystemVpn => "SSH VPN",
        other => other.label(),
    }
}

// Keep only display identities. Subscription URLs and credentials never enter history.
fn node_id(profile: &str, node: &crate::vless::Node) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (profile, &node.endpoint, &node.name).hash(&mut h);
    h.finish()
}

fn remember(history: &mut Vec<u64>, id: u64) -> bool {
    if history.first() == Some(&id) {
        return false;
    }
    history.retain(|v| *v != id);
    history.insert(0, id);
    history.truncate(128);
    true
}

fn ordered_nodes(profile: &str, sub: &crate::vless::Subscription, history: &[u64]) -> Vec<usize> {
    let mut indices: Vec<_> = (0..sub.nodes.len()).collect();
    indices.sort_by_cached_key(|&n| {
        let id = node_id(profile, &sub.nodes[n]);
        history.iter().position(|v| *v == id).unwrap_or(usize::MAX)
    });
    indices
}

impl Desktop {
    pub(super) fn sync_quick_menu(&mut self, ctx: &egui::Context) {
        WAKE.get_or_init(|| ctx.clone());
        let en = ENGLISH.get();
        let running = self.client.tunnel.is_some();
        let ready = self
            .client
            .tunnel
            .as_ref()
            .is_some_and(Connection::is_ready);
        let busy = self.client.disconnecting.is_some()
            || self.pending_switch.is_some()
            || self.closing
            || self.update.is_some() && self.available_update.is_some();
        let active = self.client.active_profile.as_ref();
        let current = active
            .and_then(|a| a.index)
            .and_then(|i| self.client.profiles.entries.get(i))
            .and_then(|p| {
                let sub = p.subscription.as_ref()?;
                Some((p, sub.nodes.get(sub.selected)?))
            });
        if ready {
            if let Some((p, node)) = current {
                if remember(&mut self.appearance.recent_nodes, node_id(&p.name, node)) {
                    self.appearance.last = Some((p.name.clone(), node.endpoint.clone()));
                    self.appearance.last_id = p.adapter_id.map(|id| format!("{id:032x}"));
                    self.save_appearance();
                }
            }
        }
        let status = if self.client.disconnecting.is_some() {
            if en {
                "Disconnecting…"
            } else {
                "Отключение…"
            }
            .to_owned()
        } else if running {
            let name = active.map(|p| p.name.as_str()).unwrap_or("VPN");
            if ready {
                format!(
                    "{} · {}",
                    name,
                    current
                        .map(|(_, node)| node.name.as_str())
                        .or_else(|| active.map(|p| mode_label(p.mode)))
                        .unwrap_or("VPN")
                )
            } else {
                format!(
                    "{} · {}",
                    if en {
                        "Connecting…"
                    } else {
                        "Подключение…"
                    },
                    name
                )
            }
        } else {
            if en {
                "Disconnected"
            } else {
                "Отключено"
            }
            .to_owned()
        };
        let rows: Vec<_> = self
            .client
            .profiles
            .entries
            .iter()
            .enumerate()
            .map(|(index, p)| {
                let mut mode = mode_label(p.mode).to_owned();
                if p.mode == Mode::Vless {
                    let key = (
                        crate::vless::probe_id(p),
                        p.subscription.as_ref().map_or(0, |s| s.selected),
                    );
                    if let Some(Some(ms)) = self.latency.values.get(&key) {
                        mode.push_str(&format!(" · {}", super::latency_label(Some(*ms))));
                    }
                }
                let mut nodes=Vec::new();
                if let Some(sub)=&p.subscription {
                    let id=crate::vless::probe_id(p);
                    mode=format!("{} VLESS · {}",if en {"Subscription"}else{"Подписка"},sub.nodes.len());
                    for n in ordered_nodes(&p.name, sub,&self.appearance.recent_nodes) {
                        let key=(id,n);
                        let ping=if self.latency.active.contains(&key) {"…".into()}else{
                            self.latency.values.get(&key).map(|d|super::latency_label(*d)).unwrap_or_default()
                        };
                        nodes.push(json!({"index":n,"name":sub.nodes[n].name,"ping":ping,"selected":sub.selected==n}));
                    }
                }
                json!({"index":index,"nodes":nodes,"name":p.name,"mode":mode_label(p.mode),"detail":mode,
                "active":ready && active.and_then(|a|a.index)==Some(index)})
            })
            .collect();
        let target = self.last_profile_index().or(self.client.profiles.selected).unwrap_or(0);
        let focus = active.and_then(|a| a.index).unwrap_or(target);
        let model = json!({
            "en": en, "light": self.appearance.light, "ready": ready, "busy": busy,
            "running": running, "status": status, "rows": rows, "focus": focus,
            "disconnecting": self.client.disconnecting.is_some(),
            "node": current.map(|(_, node)| &node.name),
        });
        let data = serde_json::to_vec(&model).unwrap_or_default();
        let changed = data != self.menu_state;
        // Eframe calls update on the AppKit thread. Native code copies only display metadata.
        let mut node = -1;
        let action = unsafe {
            ssh_menu_sync(
                data.as_ptr(),
                if changed { data.len() } else { 0 },
                &mut node,
            )
        };
        if changed {
            self.menu_state = data;
        }
        // Update only the three labels so a live reading never interrupts search or scrolling.
        if ready {
            let seconds = self.connected_since.map_or(0, |t| t.elapsed().as_secs());
            if unsafe { ssh_menu_needs_stats(seconds) } {
                let [down, up] = self.menu_rates(ctx).map(|s| std::ffi::CString::new(s).unwrap());
                unsafe { ssh_menu_stats(seconds, down.as_ptr().cast(), up.as_ptr().cast()) };
            }
        }
        if action == 0 || self.closing {
            return;
        }
        if action == -2 {
            self.pending_switch = None;
            self.pending_installer = None;
            self.closing = true;
            self.client.disconnect();
        } else if !busy {
            let target = if action == -1 && running {
                self.change_connection(None);
                ctx.request_repaint();
                return;
            } else if action == -1 {
                Some(target)
            } else {
                usize::try_from(action - 1).ok()
            };
            if let Some(i) = target.filter(|i| *i < self.client.profiles.entries.len()) {
                if node >= 0 || !self.profile_switch_on(Some(i)) {
                    if self.client.dirty()
                        || self.routing_dirty()
                        || self.new_profile_editor.is_some()
                    {
                        unsafe {
                            ssh_menu_open();
                        }
                        self.client.report(
                            Err(if en {
                                "Save or discard profile edits before switching."
                            } else {
                                "Сохраните или отмените правки профиля перед переключением."
                            }
                            .into()),
                            None,
                        );
                    } else {
                        if let Ok(n) = usize::try_from(node) {
                            if !self.client.profiles.entries[i]
                                .subscription
                                .as_ref()
                                .is_some_and(|s| n < s.nodes.len())
                            {
                                return;
                            }
                            if let Err(e) = self.client.select(Some(i)) {
                                self.client.report(Err(e), None);
                                unsafe {
                                    ssh_menu_open();
                                }
                                return;
                            }
                            if self.client.editing {
                                self.client.load_selection();
                            }
                            self.select_vless_node(i, n, true);
                        } else {
                            self.toggle_selected(Some(i));
                        }
                        if self.client.tunnel.is_none() && self.client.disconnecting.is_none() {
                            unsafe {
                                ssh_menu_open();
                            }
                        }
                    }
                }
            }
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recent_nodes_keep_original_indices_after_refresh() {
        let mut sub = crate::vless::Subscription {
            announcement: None,
            source: vec![],
            selected: 0,
            nodes: ["A", "B", "C", "D"]
                .map(|name| crate::vless::Node {
                    name: name.into(),
                    endpoint: "example.org:443".into(),
                })
                .to_vec(),
        };
        let mut h = vec![];
        for n in [2, 1, 2] {
            remember(&mut h, node_id("Wizard", &sub.nodes[n]));
        }
        assert!(!remember(&mut h, node_id("Wizard", &sub.nodes[2])));
        assert_eq!(h.len(), 2);
        assert_eq!(ordered_nodes("Wizard", &sub, &h), [2, 1, 0, 3]);
        assert_eq!(ordered_nodes("Other", &sub, &h), [0, 1, 2, 3]);
        sub.nodes.swap(0, 1);
        assert_eq!(ordered_nodes("Wizard", &sub, &h), [2, 0, 1, 3]);
    }
}
