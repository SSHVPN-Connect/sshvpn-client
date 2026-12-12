# Graph Report - sshvpn-client  (2026-12-12)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1050 nodes · 2613 edges · 50 communities (37 shown, 13 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 141 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4b157b16`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- invites.rs
- SavedProfile
- main.go
- network.rs
- running_apps.rs
- invite_ui.rs
- vpn.rs
- vpn_service.rs
- tools.rs
- vpn_log.rs
- vless.rs
- app_tunnel.rs
- ru_ranges.rs
- super
- with
- Ipv4Addr
- awg.rs
- Channel
- instance.rs
- Listener
- awg_import.rs
- Vpn
- vpn_common.rs
- WindowsTunnel
- mac/credentials.rs
- tunnel_job.rs
- updater.rs
- serve_connection
- Latency
- io
- tools-zapret.ps1
- askpass.rs
- elevation.rs
- create_listener
- Request
- .start
- read_packets
- ProfileTab
- ServiceRequest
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

## Communities (50 total, 13 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.06
Nodes (88): access_row(), access_rows_keep_compact_height_and_show_status(), progress(), strategy_picker(), accent(), action_icon(), Appearance, Artwork (+80 more)

### Community 1 - "invites.rs"
Cohesion: 0.05
Nodes (48): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, change_access(), check_network(), configure_server() (+40 more)

### Community 2 - "SavedProfile"
Cohesion: 0.06
Nodes (27): run_helper(), ActiveProfile, Client, Connection, Apps, Awg, Socks, Vpn (+19 more)

### Community 3 - "main.go"
Cohesion: 0.06
Nodes (15): configure(), main(), parse(), physical(), run(), TestLocalPair(), request, networks() (+7 more)

### Community 4 - "network.rs"
Cohesion: 0.08
Nodes (14): AdapterCache, authorize(), engine(), err(), finish(), Managed, prefixes(), Session (+6 more)

### Community 5 - "running_apps.rs"
Cohesion: 0.06
Nodes (14): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+6 more)

### Community 6 - "invite_ui.rs"
Cohesion: 0.07
Nodes (25): AccessAction, Ask, Cancel, Confirm, None, Completion, Access, AccessChanged (+17 more)

### Community 7 - "vpn.rs"
Cohesion: 0.06
Nodes (5): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), VPN_V6

### Community 8 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 9 - "tools.rs"
Cohesion: 0.12
Nodes (21): best(), check(), controls(), ControlSample, diagnostic_sites(), lang(), launch(), load() (+13 more)

### Community 10 - "vpn_log.rs"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 11 - "vless.rs"
Cohesion: 0.12
Nodes (22): setup_server(), BAD, configuration(), download(), EMPTY, FETCH, imports_links_and_lists(), loopback_vless_data_transfer() (+14 more)

### Community 12 - "app_tunnel.rs"
Cohesion: 0.14
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 13 - "ru_ranges.rs"
Cohesion: 0.16
Nodes (18): download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable(), load_with() (+10 more)

### Community 14 - "super"
Cohesion: 0.11
Nodes (5): claim(), Command, CommandExt, ManagedChild, TunnelJob

### Community 15 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 16 - "Ipv4Addr"
Cohesion: 0.23
Nodes (10): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+2 more)

### Community 17 - "awg.rs"
Cohesion: 0.16
Nodes (6): command(), error(), Request, serve(), Tunnel, validate()

### Community 18 - "Channel"
Cohesion: 0.26
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), STOP

### Community 20 - "Listener"
Cohesion: 0.19
Nodes (5): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener

### Community 21 - "awg_import.rs"
Cohesion: 0.20
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 22 - "Vpn"
Cohesion: 0.16
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 23 - "vpn_common.rs"
Cohesion: 0.19
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 24 - "WindowsTunnel"
Cohesion: 0.23
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 25 - "mac/credentials.rs"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 27 - "updater.rs"
Cohesion: 0.23
Nodes (7): ASSET, check(), prepare(), public_updates_ignore_configured_token_and_validate_installer(), update_script(), powershell_stops_at_deadline(), powershell_timeout()

### Community 28 - "serve_connection"
Cohesion: 0.21
Nodes (5): authorized_session(), console_process(), report(), serve_connection(), service_main()

### Community 29 - "Latency"
Cohesion: 0.27
Nodes (7): Key, Latency, probe_id(), ProbeEvent, Done, Started, progress_tracks_each_probe_separately()

### Community 30 - "io"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 31 - "tools-zapret.ps1"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 32 - "askpass.rs"
Cohesion: 0.22
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 33 - "elevation.rs"
Cohesion: 0.24
Nodes (6): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW(), launch()

### Community 35 - "create_listener"
Cohesion: 0.33
Nodes (7): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), run(), service_pid(), wide()

### Community 36 - "Request"
Cohesion: 0.29
Nodes (5): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), System

### Community 37 - ".start"
Cohesion: 0.47
Nodes (3): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name()

### Community 39 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

### Community 40 - "ServiceRequest"
Cohesion: 0.50
Nodes (4): ServiceRequest, Apps, Awg, Vless

## Knowledge Gaps
- **38 isolated node(s):** `Awg`, `Ssh`, `Vless`, `Check`, `RemoveExpired` (+33 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 311 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `ui.rs` to `SavedProfile`, `network.rs`, `running_apps.rs`, `invite_ui.rs`, `ProfileTab`, `tools.rs`, `vless.rs`, `ru_ranges.rs`, `Listener`, `Latency`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `Desktop` (e.g. with `Listener` and `InviteUi`) actually correct?**
  _`Desktop` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Awg`, `Ssh`, `Vless` to the rest of the system?**
  _38 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.058307533539731685 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `SavedProfile` to `ui.rs`, `invites.rs`, `network.rs`, `invite_ui.rs`, `tools.rs`, `vless.rs`, `Latency`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `Desktop`) actually correct?**
  _`SavedProfile` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `invites.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05328005328005328 - nodes in this community are weakly interconnected._