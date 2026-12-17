# Graph Report - sshvpnproject  (2026-12-17)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1512 nodes · 3716 edges · 78 communities (55 shown, 23 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 547 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b2bc259d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- vpn.rs
- Client
- instance.rs
- vpn_service.rs
- ru_ranges.rs
- app_tunnel.rs
- invite_ui.rs
- invites.rs
- tunnel.rs
- Channel
- profiles.rs
- tray.rs
- vpn_log.rs
- AccessEntry
- Profile
- .begin
- Tunnel
- updater.rs
- askpass.rs
- service_main
- redeem
- Picker
- exchange
- open_invitation
- Tray
- AccessChange
- AccessState
- authorized_session
- install-invitations.sh
- install-server.sh
- stop-client.ps1
- build-release.ps1
- network-service.ps1
- ssh-tunnel
- Profiles
- Vpn
- Ipv4Prefix
- serve_connection
- tools-zapret.ps1
- config.go
- elevation.rs
- exchange
- system_program
- rkn-progress.py
- site.js
- change_access
- Log
- create_listener
- serve_apps
- AccessState
- read_packets
- uplinkBind
- Ipv4Routing
- install-invitations.sh
- install-server.sh
- stop-client.ps1
- launch-scripts/postinstall
- scripts/postinstall
- package.sh
- sign-update.sh
- build-diagnostics.ps1
- build-release.ps1
- install-invitations.sh
- stop-client.ps1
- launch-scripts/postinstall
- sshvpn.local/net
- Profiles
- scripts/postinstall
- package.sh

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 54 edges
2. `Client` - 43 edges
3. `tr()` - 42 edges
4. `Desktop` - 39 edges
5. `muted()` - 35 edges
6. `text_color()` - 30 edges
7. `SSHQuickMenu` - 29 edges
8. `rail()` - 29 edges
9. `palette()` - 26 edges
10. `Channel` - 24 edges

## Surprising Connections (you probably didn't know these)
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs
- `english_share_and_bypass_render_in_english()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `crown_matches_server_management()` --calls--> `manages_server()`  [INFERRED]
  src/ui/tests.rs → src/ui.rs
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/awg.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (78 total, 23 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (86): lang(), list_picker(), outcome(), progress(), report_table(), strategy_table(), accent(), accent_fill() (+78 more)

### Community 1 - "vpn.rs"
Cohesion: 0.06
Nodes (17): authorized(), main(), client_config(), fields(), install(), manage(), execute(), put() (+9 more)

### Community 2 - "Client"
Cohesion: 0.06
Nodes (30): configure(), ENDPOINT, TOKEN, check(), launch(), reach(), Report, Port (+22 more)

### Community 3 - "instance.rs"
Cohesion: 0.06
Nodes (26): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+18 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.05
Nodes (13): decrypt(), encrypt(), transform(), is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW(), create_event() (+5 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.07
Nodes (15): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), command() (+7 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.09
Nodes (21): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, Completion (+13 more)

### Community 8 - "invites.rs"
Cohesion: 0.08
Nodes (33): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, change_access(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate() (+25 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.09
Nodes (16): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+8 more)

### Community 10 - "Channel"
Cohesion: 0.12
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 11 - "profiles.rs"
Cohesion: 0.08
Nodes (25): action_icon(), filled_icons_render_with_clear_margins(), Icon, glyph!, mask(), paint(), SIDE, compact_notices_wait_for_a_visible_slot() (+17 more)

### Community 12 - "tray.rs"
Cohesion: 0.06
Nodes (6): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout()

### Community 13 - "vpn_log.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 14 - "AccessEntry"
Cohesion: 0.15
Nodes (21): Ipv4Routing, MAX_ROUTES, RouteSite, apply(), Batch, Catalog, catalog(), dns_site() (+13 more)

### Community 15 - "Profile"
Cohesion: 0.14
Nodes (9): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+1 more)

### Community 16 - ".begin"
Cohesion: 0.11
Nodes (14): ActiveProfile, Connection, Apps, Awg, Socks, Vpn, main(), set_taskbar_identity() (+6 more)

### Community 17 - "Tunnel"
Cohesion: 0.17
Nodes (22): amnezia_link(), lang(), local_peer(), make_profile(), Peer, qr_bitmap(), qr_frames(), qr_version() (+14 more)

### Community 18 - "updater.rs"
Cohesion: 0.17
Nodes (18): download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable(), load_with() (+10 more)

### Community 20 - "service_main"
Cohesion: 0.17
Nodes (18): BAD, imports_links_and_lists(), validates_bundled_engine(), UNSUP, auto_group_skips_dead_members_and_respects_stop(), configuration(), fields(), imports_group_without_provider_side_effects() (+10 more)

### Community 21 - "redeem"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 23 - "Picker"
Cohesion: 0.23
Nodes (17): get(), fetch(), configuration(), download_as(), EMPTY, FETCH, Node, parse() (+9 more)

### Community 24 - "exchange"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 25 - "open_invitation"
Cohesion: 0.24
Nodes (7): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterConfig, available_name(), bypass_preserves_existing_routes_and_uses_physical_gateway(), ipv4_socket(), Routes

### Community 26 - "Tray"
Cohesion: 0.17
Nodes (9): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+1 more)

### Community 27 - "AccessChange"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 28 - "AccessState"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 29 - "authorized_session"
Cohesion: 0.26
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), STOP

### Community 30 - "install-invitations.sh"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 31 - "install-server.sh"
Cohesion: 0.16
Nodes (6): AwgPeer, MAX_APPS, migrates_bom_profile_and_reopens_multiple_profiles(), Profiles, read_json(), split_routes_normalize_prefixes_and_reject_invalid_cidrs()

### Community 32 - "stop-client.ps1"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 33 - "build-release.ps1"
Cohesion: 0.18
Nodes (3): CpuTimes, Log, Trace

### Community 34 - "network-service.ps1"
Cohesion: 0.15
Nodes (3): FILE_LOCK, NEXT_SESSION, SAMPLE_INTERVAL

### Community 35 - "ssh-tunnel"
Cohesion: 0.16
Nodes (5): icon(), Job, Manager, save_pair(), Share

### Community 36 - "Profiles"
Cohesion: 0.25
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 37 - "Vpn"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 39 - "serve_connection"
Cohesion: 0.19
Nodes (6): bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.19
Nodes (12): AccessEntry, AccessState, Active, Expired, Pending, Revoked, check_network(), configure_server() (+4 more)

### Community 41 - "config.go"
Cohesion: 0.21
Nodes (9): Key, Latency, Measurement, Https, Tcp, probe_id(), ProbeEvent, Done (+1 more)

### Community 42 - "elevation.rs"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 43 - "exchange"
Cohesion: 0.18
Nodes (3): selection_progress(), SELECTION_SECONDS, SelectionMotion

### Community 44 - "system_program"
Cohesion: 0.21
Nodes (5): authorized_session(), console_process(), report(), serve_connection(), service_main()

### Community 45 - "rkn-progress.py"
Cohesion: 0.29
Nodes (8): add_address(), check_network(), configure_interface(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket(), set_dns(), VPN_V6

### Community 46 - "site.js"
Cohesion: 0.31
Nodes (7): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy()

### Community 47 - "change_access"
Cohesion: 0.35
Nodes (9): selected_link(), Child, encrypted_json_subscription_selects_a_group(), loopback_vless_data_transfer(), probe_requires_authenticated_vless_and_http_204(), progress_tracks_each_probe_separately(), refresh_retains_server_and_protects_secrets(), URI (+1 more)

### Community 48 - "Log"
Cohesion: 0.33
Nodes (3): Bridge, https(), Prepared

### Community 49 - "create_listener"
Cohesion: 0.22
Nodes (9): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, System (+1 more)

### Community 50 - "serve_apps"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 53 - "uplinkBind"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 54 - "Ipv4Routing"
Cohesion: 0.22
Nodes (3): FETCH, MAX_BYTES, CommandExt

### Community 55 - "install-invitations.sh"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 56 - "install-server.sh"
Cohesion: 0.25
Nodes (6): Mode, Awg, Socks5, SystemVpn, Vless, addresses_stay_hidden_until_details_clicked()

### Community 59 - "scripts/postinstall"
Cohesion: 0.33
Nodes (3): Action, Quit, Tray

### Community 60 - "package.sh"
Cohesion: 0.33
Nodes (6): Action, Create, Rename, Revoke, Rotate, Dialog

### Community 61 - "sign-update.sh"
Cohesion: 0.40
Nodes (6): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), service_pid(), wide()

## Knowledge Gaps
- **57 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+52 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 439 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `instance.rs` to `ui.rs`, `Client`, `ssh-tunnel`, `vpn_service.rs`, `invite_ui.rs`, `config.go`, `profiles.rs`, `AccessEntry`, `Tunnel`, `updater.rs`, `askpass.rs`, `AccessState`, `scripts/postinstall`?**
  _High betweenness centrality (0.057) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `route_summary()`) actually correct?**
  _`SavedProfile` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _57 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05489130434782609 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `Tunnel` to `ui.rs`, `Client`, `ssh-tunnel`, `instance.rs`, `invite_ui.rs`, `invites.rs`, `tools-zapret.ps1`, `config.go`, `AccessEntry`, `Profile`, `.begin`, `change_access`, `askpass.rs`, `AccessState`, `Picker`, `install-server.sh`, `install-server.sh`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `Client` (e.g. with `.poll()` and `.show()`) actually correct?**
  _`Client` has 7 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06349206349206349 - nodes in this community are weakly interconnected._