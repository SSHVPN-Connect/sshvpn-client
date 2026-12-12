# Graph Report - sshvpn-client  (2026-12-12)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1048 nodes · 2605 edges · 45 communities (34 shown, 11 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 136 edges (avg confidence: 0.79)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e7f5470d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- SavedProfile
- network.rs
- main.go
- instance.rs
- awg.rs
- awg_import.rs
- vless.rs
- app_tunnel.rs
- vpn_service.rs
- vpn.rs
- invite_ui.rs
- tunnel.rs
- tools.rs
- vpn_log.rs
- invites.rs
- Ipv4Addr
- mac/credentials.rs
- tray.rs
- with
- duration
- Vpn
- Channel
- WindowsTunnel
- .connect
- redeem
- ServiceRequest
- tools-zapret.ps1
- open_invitation
- .start
- AccessChange
- AccessState
- read_packets
- authorized_session
- ProfileTab
- create_listener
- install-invitations.sh
- install-server.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `Desktop` - 49 edges
2. `SavedProfile` - 37 edges
3. `Client` - 36 edges
4. `tr()` - 33 edges
5. `muted()` - 26 edges
6. `Channel` - 24 edges
7. `border()` - 22 edges
8. `Profile` - 21 edges
9. `palette()` - 21 edges
10. `Ipv4Prefix` - 20 edges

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
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (45 total, 11 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.06
Nodes (86): access_row(), access_rows_keep_compact_height_and_show_status(), progress(), strategy_picker(), accent(), action_icon(), Appearance, Artwork (+78 more)

### Community 1 - "SavedProfile"
Cohesion: 0.06
Nodes (26): ActiveProfile, Client, Connection, Apps, Awg, Socks, Vpn, main() (+18 more)

### Community 2 - "network.rs"
Cohesion: 0.06
Nodes (31): AdapterCache, authorize(), engine(), err(), finish(), Managed, prefixes(), Session (+23 more)

### Community 3 - "main.go"
Cohesion: 0.06
Nodes (15): configure(), main(), parse(), physical(), run(), TestLocalPair(), request, networks() (+7 more)

### Community 4 - "instance.rs"
Cohesion: 0.05
Nodes (11): decrypt(), encrypt(), transform(), create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener (+3 more)

### Community 5 - "awg.rs"
Cohesion: 0.06
Nodes (18): command(), error(), Request, serve(), Tunnel, validate(), claim(), Command (+10 more)

### Community 6 - "awg_import.rs"
Cohesion: 0.06
Nodes (21): configure(), ENDPOINT, run_helper(), TOKEN, decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link() (+13 more)

### Community 7 - "vless.rs"
Cohesion: 0.09
Nodes (29): setup_server(), BAD, configuration(), download(), EMPTY, FETCH, imports_links_and_lists(), Key (+21 more)

### Community 8 - "app_tunnel.rs"
Cohesion: 0.09
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 9 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 10 - "vpn.rs"
Cohesion: 0.06
Nodes (5): INVITED_VPN_COMMAND, new_adapter_id(), OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors()

### Community 11 - "invite_ui.rs"
Cohesion: 0.09
Nodes (18): AccessAction, Ask, Cancel, Confirm, None, Completion, Access, AccessChanged (+10 more)

### Community 12 - "tunnel.rs"
Cohesion: 0.14
Nodes (10): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+2 more)

### Community 13 - "tools.rs"
Cohesion: 0.13
Nodes (21): best(), check(), controls(), ControlSample, diagnostic_sites(), lang(), launch(), load() (+13 more)

### Community 14 - "vpn_log.rs"
Cohesion: 0.09
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 15 - "invites.rs"
Cohesion: 0.11
Nodes (20): AccessEntry, check_network(), configure_server(), exchange(), first_setup_installs_missing_components_and_manual_update_checks_versions(), HANDLER, INVITATION_INSTALLER, INVITATIONS_MISSING (+12 more)

### Community 16 - "Ipv4Addr"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 17 - "mac/credentials.rs"
Cohesion: 0.13
Nodes (12): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW(), cipher(), decrypt(), encrypt() (+4 more)

### Community 18 - "tray.rs"
Cohesion: 0.11
Nodes (5): Action, Quit, hide(), restore(), Tray

### Community 19 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 20 - "duration"
Cohesion: 0.16
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 21 - "Vpn"
Cohesion: 0.16
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 22 - "Channel"
Cohesion: 0.34
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 23 - "WindowsTunnel"
Cohesion: 0.23
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 24 - ".connect"
Cohesion: 0.22
Nodes (6): report(), run(), service_main(), service_pid(), STOP, wide()

### Community 25 - "redeem"
Cohesion: 0.25
Nodes (9): change_access(), generate(), Imported, issue(), openssh_accepts_bootstrap_key_in_temp_directory_with_inherited_access(), redeem(), valid_public_key(), valid_user() (+1 more)

### Community 26 - "ServiceRequest"
Cohesion: 0.22
Nodes (9): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, System (+1 more)

### Community 27 - "tools-zapret.ps1"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 28 - "open_invitation"
Cohesion: 0.43
Nodes (6): invitation_accepts_combined_and_legacy_formats(), needs_legacy_code(), open_invitation(), open_ticket(), seal(), Ticket

### Community 29 - ".start"
Cohesion: 0.47
Nodes (3): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name()

### Community 30 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 31 - "AccessState"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 34 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

### Community 35 - "create_listener"
Cohesion: 0.67
Nodes (4): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status()

## Knowledge Gaps
- **38 isolated node(s):** `Awg`, `Ssh`, `Vless`, `Check`, `Vpn` (+33 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 311 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `ui.rs` to `SavedProfile`, `network.rs`, `ProfileTab`, `instance.rs`, `awg_import.rs`, `vless.rs`, `invite_ui.rs`, `tools.rs`, `tray.rs`?**
  _High betweenness centrality (0.083) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `Desktop` (e.g. with `Listener` and `InviteUi`) actually correct?**
  _`Desktop` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Awg`, `Ssh`, `Vless` to the rest of the system?**
  _38 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.059161147902869755 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `SavedProfile` to `ui.rs`, `vless.rs`, `tunnel.rs`, `tools.rs`, `invites.rs`, `redeem`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `Desktop`) actually correct?**
  _`SavedProfile` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `SavedProfile` be split into smaller, more focused modules?**
  _Cohesion score 0.06265984654731457 - nodes in this community are weakly interconnected._