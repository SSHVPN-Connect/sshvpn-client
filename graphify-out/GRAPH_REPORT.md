# Graph Report - sshvpn-client  (2026-12-12)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1074 nodes · 2680 edges · 56 communities (38 shown, 18 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 145 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2d2820c5`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- SavedProfile
- updater.rs
- main.go
- vpn_log.rs
- vpn.rs
- vpn_service.rs
- invite_ui.rs
- ru_ranges.rs
- network.rs
- tools.rs
- vless.rs
- invites.rs
- with
- super
- tunnel.rs
- app_tunnel.rs
- Ipv4Addr
- awg_import.rs
- awg.rs
- instance.rs
- vpn_common.rs
- Listener
- Vpn
- Channel
- mac/credentials.rs
- AppTunnel
- tunnel_job.rs
- Tunnel
- Latency
- io
- .apply
- .connect
- ServiceRequest
- tools-zapret.ps1
- elevation.rs
- WindowsTunnel
- redeem
- Log
- change_access
- open_invitation
- AccessState
- read_packets
- authorized_session
- create_listener
- prepare
- install-invitations.sh
- install-server.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `Desktop` - 49 edges
2. `SavedProfile` - 37 edges
3. `Client` - 36 edges
4. `tr()` - 34 edges
5. `muted()` - 26 edges
6. `Channel` - 24 edges
7. `border()` - 22 edges
8. `Profile` - 21 edges
9. `palette()` - 21 edges
10. `text_color()` - 21 edges

## Surprising Connections (you probably didn't know these)
- `download()` --calls--> `system_program()`  [INFERRED]
  src/vless.rs → src/tunnel.rs
- `Desktop` --references--> `Listener`  [INFERRED]
  src/ui.rs → src/instance.rs
- `Desktop` --references--> `InviteUi`  [INFERRED]
  src/ui.rs → src/invite_ui.rs
- `Desktop` --references--> `Ipv4Routing`  [INFERRED]
  src/ui.rs → src/profiles.rs
- `Desktop` --references--> `SavedProfile`  [INFERRED]
  src/ui.rs → src/profiles.rs

## Import Cycles
- 2-file cycle: `src/awg.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (56 total, 18 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (92): access_row(), access_rows_keep_compact_height_and_show_status(), progress(), strategy_picker(), accent(), action_icon(), Appearance, Artwork (+84 more)

### Community 1 - "SavedProfile"
Cohesion: 0.06
Nodes (26): ActiveProfile, Client, Connection, Apps, Awg, Socks, Vpn, main() (+18 more)

### Community 2 - "updater.rs"
Cohesion: 0.06
Nodes (39): configure(), ENDPOINT, run_helper(), TOKEN, add_unique(), contains(), enumerate(), Picker (+31 more)

### Community 3 - "main.go"
Cohesion: 0.06
Nodes (15): configure(), main(), parse(), physical(), run(), TestLocalPair(), request, networks() (+7 more)

### Community 4 - "vpn_log.rs"
Cohesion: 0.05
Nodes (10): Action, Quit, hide(), restore(), Tray, CpuTimes, FILE_LOCK, NEXT_SESSION (+2 more)

### Community 5 - "vpn.rs"
Cohesion: 0.06
Nodes (7): INVITED_VPN_COMMAND, new_adapter_id(), OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout()

### Community 6 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.09
Nodes (18): AccessAction, Ask, Cancel, Confirm, None, Completion, Access, AccessChanged (+10 more)

### Community 8 - "ru_ranges.rs"
Cohesion: 0.11
Nodes (20): Ipv4Prefix, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load() (+12 more)

### Community 9 - "network.rs"
Cohesion: 0.10
Nodes (11): AdapterCache, authorize(), engine(), err(), finish(), Managed, prefixes(), Session (+3 more)

### Community 10 - "tools.rs"
Cohesion: 0.14
Nodes (21): best(), check(), controls(), ControlSample, diagnostic_sites(), lang(), launch(), load() (+13 more)

### Community 11 - "vless.rs"
Cohesion: 0.14
Nodes (20): BAD, configuration(), download(), EMPTY, FETCH, imports_links_and_lists(), loopback_vless_data_transfer(), MAX (+12 more)

### Community 12 - "invites.rs"
Cohesion: 0.11
Nodes (18): AccessEntry, check_network(), configure_server(), first_setup_installs_missing_components_and_manual_update_checks_versions(), HANDLER, INVITATION_INSTALLER, INVITATIONS_MISSING, INVITATIONS_REQUIRED (+10 more)

### Community 13 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 14 - "super"
Cohesion: 0.12
Nodes (5): claim(), Command, CommandExt, ManagedChild, TunnelJob

### Community 15 - "tunnel.rs"
Cohesion: 0.23
Nodes (9): exchange(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+1 more)

### Community 16 - "app_tunnel.rs"
Cohesion: 0.17
Nodes (5): configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 17 - "Ipv4Addr"
Cohesion: 0.26
Nodes (6): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name(), bypass_preserves_existing_routes_and_uses_physical_gateway(), ipv4_socket(), Routes

### Community 18 - "awg_import.rs"
Cohesion: 0.17
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 19 - "awg.rs"
Cohesion: 0.21
Nodes (6): command(), error(), Request, serve(), Tunnel, validate()

### Community 21 - "vpn_common.rs"
Cohesion: 0.16
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 22 - "Listener"
Cohesion: 0.19
Nodes (5): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener

### Community 23 - "Vpn"
Cohesion: 0.16
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 24 - "Channel"
Cohesion: 0.34
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 25 - "mac/credentials.rs"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 29 - "Latency"
Cohesion: 0.27
Nodes (7): Key, Latency, probe_id(), ProbeEvent, Done, Started, progress_tracks_each_probe_separately()

### Community 30 - "io"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 31 - ".apply"
Cohesion: 0.29
Nodes (8): add_address(), check_network(), configure_interface(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket(), set_dns(), VPN_V6

### Community 32 - ".connect"
Cohesion: 0.22
Nodes (6): report(), run(), service_main(), service_pid(), STOP, wide()

### Community 33 - "ServiceRequest"
Cohesion: 0.22
Nodes (9): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, System (+1 more)

### Community 34 - "tools-zapret.ps1"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 35 - "elevation.rs"
Cohesion: 0.24
Nodes (6): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW(), launch()

### Community 36 - "WindowsTunnel"
Cohesion: 0.28
Nodes (5): forward(), Network, Local, Service, WindowsTunnel

### Community 38 - "redeem"
Cohesion: 0.33
Nodes (8): generate(), Imported, issue(), openssh_accepts_bootstrap_key_in_temp_directory_with_inherited_access(), redeem(), request(), valid_public_key(), write_bootstrap_key()

### Community 40 - "change_access"
Cohesion: 0.25
Nodes (7): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, change_access(), valid_user()

### Community 41 - "open_invitation"
Cohesion: 0.43
Nodes (6): invitation_accepts_combined_and_legacy_formats(), needs_legacy_code(), open_invitation(), open_ticket(), seal(), Ticket

### Community 42 - "AccessState"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 45 - "create_listener"
Cohesion: 0.67
Nodes (4): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status()

## Knowledge Gaps
- **38 isolated node(s):** `Awg`, `Ssh`, `Vless`, `Connection`, `Routing` (+33 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 317 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `ui.rs` to `SavedProfile`, `updater.rs`, `vpn_log.rs`, `invite_ui.rs`, `ru_ranges.rs`, `tools.rs`, `prepare`, `Listener`, `Latency`?**
  _High betweenness centrality (0.090) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `Desktop` (e.g. with `Listener` and `InviteUi`) actually correct?**
  _`Desktop` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Awg`, `Ssh`, `Vless` to the rest of the system?**
  _38 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05469309768330547 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `SavedProfile` to `ui.rs`, `redeem`, `change_access`, `tools.rs`, `vless.rs`, `invites.rs`, `prepare`, `tunnel.rs`, `Latency`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `Desktop`) actually correct?**
  _`SavedProfile` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `SavedProfile` be split into smaller, more focused modules?**
  _Cohesion score 0.06409130816505706 - nodes in this community are weakly interconnected._