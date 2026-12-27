# Graph Report - sshvpnproject  (2026-12-27)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2278 nodes · 6299 edges · 111 communities (84 shown, 27 thin omitted)
- Extraction: 80% EXTRACTED · 20% INFERRED · 0% AMBIGUOUS · INFERRED: 1279 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `be7324fb`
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
- ServiceRequest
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
- scripts/postinstall
- network-service.ps1
- ssh-tunnel
- ProfileTab
- adapter_label
- install-invitations.sh
- install-server.sh
- stop-client.ps1
- launch-scripts/postinstall
- scripts/postinstall
- package.sh
- sign-update.sh
- build-diagnostics.ps1
- build-release.ps1
- uplinkBind
- ProfileTab
- launch-scripts/postinstall
- scripts/postinstall
- sign-update.sh
- network-service.ps1
- openflux.ps1
- ssh-tunnel
- sshvpn.local/net
- Profiles
- package.sh
- sign-update.sh
- sign-update.sh
- build-diagnostics.ps1
- build-release.ps1
- network-service.ps1
- openflux.ps1
- ssh-tunnel
- openflux.ps1
- ssh-tunnel
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 96 edges
2. `muted()` - 77 edges
3. `Client` - 69 edges
4. `tr()` - 66 edges
5. `text_color()` - 62 edges
6. `Desktop` - 48 edges
7. `rail()` - 46 edges
8. `layout_fixture()` - 44 edges
9. `accent()` - 37 edges
10. `mix()` - 35 edges

## Surprising Connections (you probably didn't know these)
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `sidebar_reverses_without_jumping()` --calls--> `sidebar_body()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `transition_eases_to_rest_and_respects_disabled_motion()` --calls--> `enter_progress()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`

## Communities (111 total, 27 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.06
Nodes (58): decrypt(), announcement(), BAD, configuration(), download_as(), EMPTY, feed(), FETCH (+50 more)

### Community 1 - "vpn.rs"
Cohesion: 0.08
Nodes (43): addresses_stay_hidden_until_details_clicked(), choices(), error(), Exit, exit_address(), Job, label(), caption() (+35 more)

### Community 2 - "Client"
Cohesion: 0.05
Nodes (33): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), check() (+25 more)

### Community 3 - "instance.rs"
Cohesion: 0.06
Nodes (54): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input() (+46 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.10
Nodes (45): action_note(), activity(), activity_icon(), animated_flag(), animated_modal(), busy_action(), Cells, control() (+37 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.05
Nodes (30): attach_running(), Check, Container, Inventory, only_a_successful_empty_check_allows_installation(), Reply, unique_running(), detect_import() (+22 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.06
Nodes (28): SSHList, -isFlipped, SSHMenuButton, -acceptsFirstMouse, -hitTest, -mouseEntered, -mouseExited, -stylehover (+20 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.12
Nodes (24): Desktop, method_preview(), route_description(), switch_dialog(), localized_notice(), tr(), Desktop, routing_fields() (+16 more)

### Community 8 - "invites.rs"
Cohesion: 0.13
Nodes (27): accent(), accent_fill(), border(), card(), node(), tile(), route_summary(), landscape() (+19 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.09
Nodes (17): hit(), local(), Desktop, Picker, Desktop, compact_name(), emoji_svg(), latency_color() (+9 more)

### Community 10 - "Channel"
Cohesion: 0.08
Nodes (38): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, AccessEntry, change_access(), check_network() (+30 more)

### Community 11 - "profiles.rs"
Cohesion: 0.10
Nodes (12): diagram(), exit_action(), Panel, toggle(), Desktop, select_application(), select_file(), footer_keeps_primary_on_the_right_and_wraps_without_overflow() (+4 more)

### Community 12 - "tray.rs"
Cohesion: 0.08
Nodes (21): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, Completion (+13 more)

### Community 13 - "vpn_log.rs"
Cohesion: 0.10
Nodes (34): is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW(), API, Asset, ASSET, check() (+26 more)

### Community 14 - "AccessEntry"
Cohesion: 0.10
Nodes (23): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+15 more)

### Community 15 - "Profile"
Cohesion: 0.06
Nodes (7): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout(), Traffic

### Community 16 - ".begin"
Cohesion: 0.13
Nodes (30): assign(), client_id(), command(), connect(), call(), destination(), device_rules(), discover() (+22 more)

### Community 17 - "Tunnel"
Cohesion: 0.08
Nodes (12): Appearance, draw_crown(), HOVER_DURATION, changed(), flag_invalid(), mark_done(), RowChange, showing_done() (+4 more)

### Community 18 - "updater.rs"
Cohesion: 0.12
Nodes (13): exchange(), exchange_tracked(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command() (+5 more)

### Community 19 - "askpass.rs"
Cohesion: 0.06
Nodes (10): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, console_process(), MAX_REQUEST, PIPE, PIPE_BUFFER, POLL (+2 more)

### Community 20 - "service_main"
Cohesion: 0.10
Nodes (16): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy(), add_unique() (+8 more)

### Community 21 - "redeem"
Cohesion: 0.16
Nodes (20): Ipv4Routing, RouteSite, apply(), Batch, Catalog, catalog(), dns_site(), domain() (+12 more)

### Community 22 - "ServiceRequest"
Cohesion: 0.09
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE

### Community 23 - "Picker"
Cohesion: 0.09
Nodes (18): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+10 more)

### Community 24 - "exchange"
Cohesion: 0.09
Nodes (19): Action, Create, Rename, Revoke, Rotate, amnezia_link(), amnezia_qr_at_byte_capacity(), Dialog (+11 more)

### Community 26 - "Tray"
Cohesion: 0.11
Nodes (16): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), interface_bytes() (+8 more)

### Community 27 - "AccessChange"
Cohesion: 0.12
Nodes (15): progress(), report_table(), error_color(), paint(), mint(), field_feedback(), dialog_title(), form_field() (+7 more)

### Community 29 - "authorized_session"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 30 - "install-invitations.sh"
Cohesion: 0.16
Nodes (10): change(), containers(), create_replacement(), discover(), docker(), flux_action(), inventory(), manage() (+2 more)

### Community 31 - "install-server.sh"
Cohesion: 0.14
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 32 - "stop-client.ps1"
Cohesion: 0.16
Nodes (15): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, linked(), managed_peer_uses_owner_instead_of_public_endpoint() (+7 more)

### Community 33 - "build-release.ps1"
Cohesion: 0.15
Nodes (15): Profiles, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), Login, migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles (+7 more)

### Community 34 - "network-service.ps1"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 35 - "ssh-tunnel"
Cohesion: 0.24
Nodes (21): cascade_peer(), device_os(), lang(), local_peer(), make_profile(), Peer, pool_peer(), register() (+13 more)

### Community 36 - "Profiles"
Cohesion: 0.17
Nodes (18): download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable(), load_with() (+10 more)

### Community 37 - "Vpn"
Cohesion: 0.11
Nodes (6): Action, Quit, hide(), restore(), Tray, visible()

### Community 38 - "Ipv4Prefix"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 39 - "serve_connection"
Cohesion: 0.16
Nodes (14): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+6 more)

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.15
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 41 - "config.go"
Cohesion: 0.19
Nodes (11): client_config(), device_name(), fields(), install(), manage(), execute(), put(), sync() (+3 more)

### Community 42 - "elevation.rs"
Cohesion: 0.12
Nodes (4): claim(), Command, ManagedChild, TunnelJob

### Community 43 - "exchange"
Cohesion: 0.19
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 44 - "system_program"
Cohesion: 0.15
Nodes (10): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED (+2 more)

### Community 45 - "rkn-progress.py"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 46 - "site.js"
Cohesion: 0.20
Nodes (4): Desktop, UpdateJob, Check, Download

### Community 47 - "change_access"
Cohesion: 0.24
Nodes (10): section_title(), server_icon(), Job, Reply, Service, service_actions(), service_details(), service_rows_fit_the_panel_and_align_statuses() (+2 more)

### Community 50 - "serve_apps"
Cohesion: 0.26
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), STOP

### Community 51 - "AccessState"
Cohesion: 0.22
Nodes (11): GAP, HEIGHT, item(), list(), list_picker(), popup(), PROFILE_HEIGHT, Rows (+3 more)

### Community 53 - "uplinkBind"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 55 - "install-invitations.sh"
Cohesion: 0.22
Nodes (6): info(), install(), installer(), manage(), service(), Channel

### Community 56 - "install-server.sh"
Cohesion: 0.26
Nodes (8): XrayTests, existing_link(), generate(), install(), link(), owned_state(), run(), validate()

### Community 57 - "stop-client.ps1"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 58 - "launch-scripts/postinstall"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 59 - "scripts/postinstall"
Cohesion: 0.19
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 60 - "package.sh"
Cohesion: 0.16
Nodes (6): networks(), waitAWG(), TestXrayBridge(), localBridge, profile, request

### Community 61 - "sign-update.sh"
Cohesion: 0.16
Nodes (11): Demo, Connecting, Disconnecting, Offline, Online, Home, mode_name(), Switch (+3 more)

### Community 62 - "build-diagnostics.ps1"
Cohesion: 0.22
Nodes (9): parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake(), TestVLESSConfig() (+1 more)

### Community 63 - "build-release.ps1"
Cohesion: 0.23
Nodes (3): Ready, Session, Vpn

### Community 64 - "install-invitations.sh"
Cohesion: 0.21
Nodes (9): profile_subtitle(), Subtitle, subtitle_follows_the_main_strip_with_a_one_pass_late_update(), SubtitleSlide, Technology, Awg, OpenFlux, Ssh (+1 more)

### Community 65 - "stop-client.ps1"
Cohesion: 0.28
Nodes (6): adapter_sample(), format_rate(), Meter, Rates, Sample, speed_units()

### Community 66 - "launch-scripts/postinstall"
Cohesion: 0.30
Nodes (6): cipher(), encrypt(), random(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 68 - "network-service.ps1"
Cohesion: 0.24
Nodes (6): domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 69 - "ssh-tunnel"
Cohesion: 0.20
Nodes (7): FETCH, get(), MAX_BYTES, request(), subscription(), CommandExt, fetch()

### Community 70 - "ProfileTab"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 71 - "adapter_label"
Cohesion: 0.24
Nodes (4): authorized_session(), report(), serve_connection(), service_main()

### Community 72 - "install-invitations.sh"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 73 - "install-server.sh"
Cohesion: 0.20
Nodes (6): AwgPeer, MAX_APPS, MAX_ROUTES, migrates_bom_profile_and_reopens_multiple_profiles(), read_json(), split_routes_normalize_prefixes_and_reject_invalid_cidrs()

### Community 74 - "stop-client.ps1"
Cohesion: 0.25
Nodes (8): zapret_check_keeps_strategy_section_in_place(), Access, GAP, HEADER, lang(), one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING, save_credentials()

### Community 75 - "launch-scripts/postinstall"
Cohesion: 0.22
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 77 - "package.sh"
Cohesion: 0.24
Nodes (4): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO

### Community 78 - "sign-update.sh"
Cohesion: 0.20
Nodes (5): read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), read_packets(), vpn_rejects_the_retired_server_install_request(), vpn_stream_starts_with_a_packet_greeting()

### Community 80 - "build-release.ps1"
Cohesion: 0.25
Nodes (4): IdleReturn, INTERVALS, PAGE, SCENES

### Community 82 - "ProfileTab"
Cohesion: 0.29
Nodes (3): setup_progress_keeps_the_final_response(), setup_server(), SetupProgress

### Community 83 - "launch-scripts/postinstall"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 84 - "scripts/postinstall"
Cohesion: 0.29
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 86 - "sign-update.sh"
Cohesion: 0.29
Nodes (3): Artwork, Assets, windows_allows_motion()

### Community 87 - "network-service.ps1"
Cohesion: 0.43
Nodes (5): Route, Empty, Flux, Native, Ssh

### Community 88 - "openflux.ps1"
Cohesion: 0.33
Nodes (7): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), run(), service_pid(), wide()

### Community 89 - "ssh-tunnel"
Cohesion: 0.47
Nodes (3): selection_progress(), SELECTION_SECONDS, SelectionMotion

### Community 90 - "sshvpn.local/net"
Cohesion: 0.47
Nodes (4): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterConfig, available_name()

### Community 91 - "Profiles"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 92 - "package.sh"
Cohesion: 0.40
Nodes (5): PowerState, Busy, Empty, Offline, Online

### Community 93 - "sign-update.sh"
Cohesion: 0.40
Nodes (5): ProfileTab, Cascade, Connection, Routing, Users

### Community 94 - "sign-update.sh"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

## Knowledge Gaps
- **104 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-mouseEntered`, `-mouseExited` (+99 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 567 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **27 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `ssh-tunnel` to `ui.rs`, `vpn.rs`, `Client`, `ru_ranges.rs`, `invite_ui.rs`, `Channel`, `profiles.rs`, `tray.rs`, `AccessEntry`, `updater.rs`, `redeem`, `Picker`, `exchange`, `AccessChange`, `AccessState`, `stop-client.ps1`, `build-release.ps1`, `serve_connection`, `system_program`, `site.js`, `change_access`, `install-server.sh`, `stop-client.ps1`, `uplinkBind`, `ProfileTab`, `build-release.ps1`?**
  _High betweenness centrality (0.067) - this node is a cross-community bridge._
- **Are the 16 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 16 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _104 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.060534822215692036 - nodes in this community are weakly interconnected._
- **Why does `Desktop` connect `site.js` to `ui.rs`, `Client`, `instance.rs`, `ru_ranges.rs`, `invite_ui.rs`, `invites.rs`, `profiles.rs`, `tray.rs`, `Tunnel`, `redeem`, `ServiceRequest`, `exchange`, `open_invitation`, `AccessState`, `ssh-tunnel`, `Profiles`, `Vpn`, `serve_connection`, `sign-update.sh`, `install-invitations.sh`, `network-service.ps1`, `stop-client.ps1`, `uplinkBind`, `ProfileTab`, `sign-update.sh`, `network-service.ps1`, `sign-update.sh`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 71 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0795196364816618 - nodes in this community are weakly interconnected._