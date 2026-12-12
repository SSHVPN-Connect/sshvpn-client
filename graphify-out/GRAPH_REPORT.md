# Graph Report - sshvpn-client  (2026-12-12)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 746 nodes · 1872 edges · 38 communities (28 shown, 10 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 52 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2c25525d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- Client
- app_tunnel.rs
- invite_ui.rs
- vpn.rs
- vpn_service.rs
- credentials.rs
- running_apps.rs
- ru_ranges.rs
- instance.rs
- invites.rs
- vpn_log.rs
- tray.rs
- tunnel.rs
- Vpn
- Channel
- WindowsTunnel
- Ipv4Addr
- .apply
- .connect
- system_program
- Tunnel
- ServiceRequest
- change_access
- Log
- read_packets
- open_invitation
- authorized_session
- ProfileTab
- create_listener
- install-invitations.sh
- install-server.sh
- ssh-tunnel

## God Nodes (most connected - your core abstractions)
1. `Desktop` - 41 edges
2. `Client` - 34 edges
3. `tr()` - 27 edges
4. `SavedProfile` - 25 edges
5. `Channel` - 22 edges
6. `muted()` - 22 edges
7. `Profile` - 19 edges
8. `access_row()` - 19 edges
9. `border()` - 19 edges
10. `Tunnel` - 18 edges

## Surprising Connections (you probably didn't know these)
- `Desktop` --references--> `Listener`  [INFERRED]
  src/ui.rs → src/instance.rs
- `Desktop` --references--> `InviteUi`  [INFERRED]
  src/ui.rs → src/invite_ui.rs
- `Desktop` --references--> `Ipv4Routing`  [INFERRED]
  src/ui.rs → src/profiles.rs
- `Desktop` --references--> `SavedProfile`  [INFERRED]
  src/ui.rs → src/profiles.rs
- `Desktop` --references--> `RuRanges`  [INFERRED]
  src/ui.rs → src/ru_ranges.rs

## Import Cycles
- None detected.

## Communities (38 total, 10 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.07
Nodes (73): access_row(), access_rows_keep_compact_height_and_show_status(), accent(), action_icon(), Appearance, Artwork, Assets, background() (+65 more)

### Community 1 - "Client"
Cohesion: 0.07
Nodes (23): ActiveProfile, Client, Connection, Apps, Socks, Vpn, main(), profile_actions_keep_drafts_and_credentials_separate() (+15 more)

### Community 2 - "app_tunnel.rs"
Cohesion: 0.07
Nodes (9): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), closing_job_terminates_both_tunnel_processes() (+1 more)

### Community 3 - "invite_ui.rs"
Cohesion: 0.07
Nodes (25): AccessAction, Ask, Cancel, Confirm, None, Completion, Access, AccessChanged (+17 more)

### Community 4 - "vpn.rs"
Cohesion: 0.06
Nodes (7): HELLO, INVITED_VPN_COMMAND, MULTI_HELLO, new_adapter_id(), OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors()

### Community 5 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 6 - "credentials.rs"
Cohesion: 0.08
Nodes (16): decrypt(), encrypt(), transform(), is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW() (+8 more)

### Community 7 - "running_apps.rs"
Cohesion: 0.08
Nodes (13): configure(), ENDPOINT, run_helper(), TOKEN, add_unique(), contains(), enumerate(), Picker (+5 more)

### Community 8 - "ru_ranges.rs"
Cohesion: 0.11
Nodes (20): Ipv4Prefix, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load() (+12 more)

### Community 9 - "instance.rs"
Cohesion: 0.09
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE

### Community 10 - "invites.rs"
Cohesion: 0.09
Nodes (16): configure_server(), first_setup_installs_missing_components_and_manual_update_checks_versions(), HANDLER, INVITATION_INSTALLER, INVITATIONS_MISSING, INVITATIONS_REQUIRED, Issued, LIST_COMMAND (+8 more)

### Community 11 - "vpn_log.rs"
Cohesion: 0.09
Nodes (5): CpuTimes, FILE_LOCK, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 12 - "tray.rs"
Cohesion: 0.11
Nodes (5): Action, Quit, hide(), restore(), Tray

### Community 13 - "tunnel.rs"
Cohesion: 0.22
Nodes (8): exchange(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error()

### Community 14 - "Vpn"
Cohesion: 0.13
Nodes (8): bounded_output(), cancelled_download_worker_stops_its_child(), Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 15 - "Channel"
Cohesion: 0.33
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 16 - "WindowsTunnel"
Cohesion: 0.21
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 17 - "Ipv4Addr"
Cohesion: 0.37
Nodes (3): bypass_preserves_existing_routes_and_uses_physical_gateway(), ipv4_socket(), Routes

### Community 18 - ".apply"
Cohesion: 0.29
Nodes (8): add_address(), check_network(), configure_interface(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket(), set_dns(), VPN_V6

### Community 19 - ".connect"
Cohesion: 0.22
Nodes (6): report(), run(), service_main(), service_pid(), STOP, wide()

### Community 20 - "system_program"
Cohesion: 0.27
Nodes (9): generate(), Imported, issue(), openssh_accepts_bootstrap_key_in_temp_directory_with_inherited_access(), redeem(), request(), valid_public_key(), write_bootstrap_key() (+1 more)

### Community 22 - "ServiceRequest"
Cohesion: 0.28
Nodes (7): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, System

### Community 23 - "change_access"
Cohesion: 0.25
Nodes (7): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, change_access(), valid_user()

### Community 24 - "Log"
Cohesion: 0.32
Nodes (4): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name(), Log

### Community 25 - "read_packets"
Cohesion: 0.29
Nodes (5): multi_vpn_rejects_addresses_outside_session_slots(), read_greeting(), read_packets(), vpn_rejects_the_retired_server_install_request(), vpn_stream_starts_with_a_packet_greeting()

### Community 26 - "open_invitation"
Cohesion: 0.43
Nodes (6): invitation_accepts_combined_and_legacy_formats(), needs_legacy_code(), open_invitation(), open_ticket(), seal(), Ticket

### Community 28 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

### Community 29 - "create_listener"
Cohesion: 0.67
Nodes (4): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status()

## Knowledge Gaps
- **30 isolated node(s):** `Check`, `Vpn`, `Key`, `Password`, `Socks5` (+25 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 235 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `ui.rs` to `Client`, `invite_ui.rs`, `running_apps.rs`, `ru_ranges.rs`, `instance.rs`, `invites.rs`, `tray.rs`, `ProfileTab`?**
  _High betweenness centrality (0.089) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `Desktop` (e.g. with `Listener` and `InviteUi`) actually correct?**
  _`Desktop` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Check`, `Vpn`, `Key` to the rest of the system?**
  _30 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06761654793150856 - nodes in this community are weakly interconnected._
- **Why does `Client` connect `Client` to `ui.rs`, `WindowsTunnel`, `invite_ui.rs`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `tr()` (e.g. with `access_row()` and `.show()`) actually correct?**
  _`tr()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `Client` be split into smaller, more focused modules?**
  _Cohesion score 0.0701484895033282 - nodes in this community are weakly interconnected._