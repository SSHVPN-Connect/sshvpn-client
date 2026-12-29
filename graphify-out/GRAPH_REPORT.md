# Graph Report - sshvpnproject  (2026-12-29)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2380 nodes · 6531 edges · 118 communities (93 shown, 25 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1340 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `833c972b`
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
- Ipv4Routing
- install-invitations.sh
- install-server.sh
- stop-client.ps1
- launch-scripts/postinstall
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
- package.sh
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
- build-diagnostics.ps1
- build-release.ps1
- network-service.ps1
- install-invitations.sh
- install-server.sh
- stop-client.ps1
- sign-update.sh
- build-diagnostics.ps1
- openflux.ps1
- ssh-tunnel

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 96 edges
2. `muted()` - 80 edges
3. `Client` - 70 edges
4. `tr()` - 66 edges
5. `text_color()` - 65 edges
6. `Desktop` - 49 edges
7. `layout_fixture()` - 47 edges
8. `rail()` - 47 edges
9. `compact_pill()` - 39 edges
10. `accent()` - 37 edges

## Surprising Connections (you probably didn't know these)
- `synced_rule_shows_all_lists_and_balanced_exits()` --calls--> `choices()`  [INFERRED]
  src/ui/cascade/tests.rs → src/ui/cascade.rs
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`

## Communities (118 total, 25 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (63): announcement(), BAD, configuration(), download_as(), EMPTY, fallback_time(), feed(), FETCH (+55 more)

### Community 1 - "vpn.rs"
Cohesion: 0.08
Nodes (42): choices(), error(), Exit, exit_address(), Panel, section_break(), Job, label() (+34 more)

### Community 2 - "Client"
Cohesion: 0.06
Nodes (58): picker_accumulates_choices_across_searches(), cascade_exit_uses_resolved_endpoint(), cascade_menu_and_route_labels_fit_narrow_windows(), probe_only_reports_changed_exit_or_ip(), shared_dropdowns_at_700_in_both_themes(), synced_rule_shows_all_lists_and_balanced_exits(), click(), demo_never_runs_profile_actions() (+50 more)

### Community 3 - "instance.rs"
Cohesion: 0.08
Nodes (50): addresses_stay_hidden_until_details_clicked(), accent_fill(), field_feedback(), action_note(), activity(), activity_icon(), animated_flag(), animated_modal() (+42 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.10
Nodes (34): accent(), border(), card(), diagram(), node(), tile(), route_summary(), item() (+26 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.07
Nodes (39): Ipv4Prefix, Ipv4Routing, MAX_ROUTES, RouteSite, apply(), Batch, Catalog, catalog() (+31 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.08
Nodes (39): Action, Create, Rename, Revoke, Rotate, amnezia_link(), amnezia_qr_at_byte_capacity(), cascade_peer() (+31 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.06
Nodes (28): SSHList, -isFlipped, SSHMenuButton, -acceptsFirstMouse, -hitTest, -mouseEntered, -mouseExited, -stylehover (+20 more)

### Community 8 - "invites.rs"
Cohesion: 0.08
Nodes (39): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, AccessEntry, change_access(), check_network() (+31 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.08
Nodes (21): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, Completion (+13 more)

### Community 10 - "Channel"
Cohesion: 0.08
Nodes (19): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), interface_bytes() (+11 more)

### Community 11 - "profiles.rs"
Cohesion: 0.12
Nodes (34): assign(), client_id(), command(), connect(), call(), destination(), device_rules(), discover() (+26 more)

### Community 12 - "tray.rs"
Cohesion: 0.09
Nodes (22): check(), launch(), reach(), Report, Port, Sites, SiteReport, urls() (+14 more)

### Community 13 - "vpn_log.rs"
Cohesion: 0.13
Nodes (18): Desktop, method_preview(), route_description(), tr(), mark_done(), showing_done(), Desktop, routing_fields() (+10 more)

### Community 14 - "AccessEntry"
Cohesion: 0.06
Nodes (7): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout(), Traffic

### Community 15 - "Profile"
Cohesion: 0.09
Nodes (18): new_adapter_id(), app_id(), check(), dns_adapter_has_no_default_route_or_plaintext_fallback(), DNS_ALIAS, DNS_RETRY_WINDOW, Engine, GENERATION (+10 more)

### Community 16 - ".begin"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 17 - "Tunnel"
Cohesion: 0.13
Nodes (12): exchange_tracked(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy() (+4 more)

### Community 18 - "updater.rs"
Cohesion: 0.09
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE

### Community 19 - "askpass.rs"
Cohesion: 0.09
Nodes (18): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+10 more)

### Community 20 - "service_main"
Cohesion: 0.08
Nodes (10): Artwork, Assets, draw_crown(), select_application(), select_file(), HOVER_DURATION, localized_notice(), Toast (+2 more)

### Community 21 - "redeem"
Cohesion: 0.13
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 22 - "ServiceRequest"
Cohesion: 0.13
Nodes (17): credentials_and_editable_logins_are_distinct(), only_admin_with_credentials_can_be_added(), same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job (+9 more)

### Community 24 - "exchange"
Cohesion: 0.12
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 25 - "open_invitation"
Cohesion: 0.17
Nodes (13): Desktop, compact_name(), emoji_svg(), latency_color(), latency_label(), name_text(), name_tip(), node_hint() (+5 more)

### Community 26 - "Tray"
Cohesion: 0.15
Nodes (8): Desktop, Method, Desktop, Picker, Switch, Node, Profile, Protocol

### Community 28 - "AccessState"
Cohesion: 0.14
Nodes (17): Profiles, SavedProfile, PreferredMethod, LinkedSsh, Native, OpenFlux, ConnectionMethod, Flux (+9 more)

### Community 29 - "authorized_session"
Cohesion: 0.16
Nodes (15): SavedProfile, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), Login, migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles (+7 more)

### Community 30 - "install-invitations.sh"
Cohesion: 0.15
Nodes (4): Counts, loopback_counts_both_directions_and_releases_port(), Relay, Stream

### Community 31 - "install-server.sh"
Cohesion: 0.16
Nodes (9): change(), containers(), create_replacement(), discover(), docker(), inventory(), manage(), update() (+1 more)

### Community 32 - "stop-client.ps1"
Cohesion: 0.10
Nodes (7): Action, Quit, hide(), restore(), Tray, visible(), routing_info_click_pins_hint_without_changing_switch()

### Community 33 - "build-release.ps1"
Cohesion: 0.19
Nodes (7): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), service_pid(), STOP

### Community 34 - "network-service.ps1"
Cohesion: 0.17
Nodes (11): client_config(), device_name(), fields(), install(), manage(), execute(), put(), sync() (+3 more)

### Community 36 - "Profiles"
Cohesion: 0.20
Nodes (21): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), latest() (+13 more)

### Community 37 - "Vpn"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 38 - "Ipv4Prefix"
Cohesion: 0.23
Nodes (11): caption(), drag_and_preview_on_narrow_and_wide_maps(), DragDevice, fallback_valid(), fixture(), flag(), Map, map_edit_preserves_shared_fallback_and_rejects_cycles() (+3 more)

### Community 39 - "serve_connection"
Cohesion: 0.12
Nodes (5): claim(), Command, CommandExt, ManagedChild, TunnelJob

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.15
Nodes (9): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+1 more)

### Community 41 - "config.go"
Cohesion: 0.16
Nodes (14): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+6 more)

### Community 42 - "elevation.rs"
Cohesion: 0.15
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 43 - "exchange"
Cohesion: 0.19
Nodes (10): switch_dialog(), section_title(), server_icon(), service_actions(), footer_keeps_primary_on_the_right_and_wraps_without_overflow(), dialog_frame(), dialog_title(), input_frame() (+2 more)

### Community 44 - "system_program"
Cohesion: 0.23
Nodes (8): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterConfig, available_name(), bypass_preserves_existing_routes_and_uses_physical_gateway(), ipv4_socket(), Routes, uplink_name()

### Community 45 - "rkn-progress.py"
Cohesion: 0.13
Nodes (13): profile_subtitle(), Subtitle, subtitle_follows_the_main_strip_with_a_one_pass_late_update(), SubtitleSlide, Technology, Awg, OpenFlux, Ssh (+5 more)

### Community 46 - "site.js"
Cohesion: 0.19
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 47 - "change_access"
Cohesion: 0.15
Nodes (10): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED (+2 more)

### Community 48 - "Log"
Cohesion: 0.23
Nodes (7): info(), install(), installer(), manage(), service(), flux_action(), Channel

### Community 49 - "create_listener"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 50 - "serve_apps"
Cohesion: 0.25
Nodes (8): XrayTests, existing_link(), generate(), install(), link(), owned_state(), run(), validate()

### Community 51 - "AccessState"
Cohesion: 0.25
Nodes (10): lang(), outcome(), progress(), report_table(), strategy_table(), exit_action(), error_color(), mint() (+2 more)

### Community 52 - "read_packets"
Cohesion: 0.16
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 53 - "uplinkBind"
Cohesion: 0.15
Nodes (4): setup_progress_keeps_the_final_response(), setup_server(), SetupProgress, Form

### Community 55 - "install-invitations.sh"
Cohesion: 0.12
Nodes (5): AwgPeer, MAX_APPS, migrates_bom_profile_and_reopens_multiple_profiles(), read_json(), split_routes_normalize_prefixes_and_reject_invalid_cidrs()

### Community 56 - "install-server.sh"
Cohesion: 0.19
Nodes (4): Desktop, UpdateJob, Check, Download

### Community 57 - "stop-client.ps1"
Cohesion: 0.21
Nodes (8): Home, adapter_sample(), format_rate(), Meter, paint(), Rates, Sample, speed_units()

### Community 58 - "launch-scripts/postinstall"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 60 - "package.sh"
Cohesion: 0.14
Nodes (3): FILE_LOCK, NEXT_SESSION, SAMPLE_INTERVAL

### Community 61 - "sign-update.sh"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 62 - "build-diagnostics.ps1"
Cohesion: 0.15
Nodes (11): PowerState, Busy, Empty, Offline, Online, mode_name(), Route, Empty (+3 more)

### Community 63 - "build-release.ps1"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 64 - "install-invitations.sh"
Cohesion: 0.16
Nodes (6): networks(), waitAWG(), TestXrayBridge(), localBridge, profile, request

### Community 65 - "stop-client.ps1"
Cohesion: 0.15
Nodes (13): detect_import(), first_import_source(), host_tabs_keep_ssh_login_but_import_never_receives_password(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless (+5 more)

### Community 66 - "launch-scripts/postinstall"
Cohesion: 0.19
Nodes (11): authorized_session(), console_process(), create_listener(), owner(), start_listener(), trusted_session(), listener(), listener_acl() (+3 more)

### Community 67 - "scripts/postinstall"
Cohesion: 0.30
Nodes (6): attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile

### Community 68 - "network-service.ps1"
Cohesion: 0.20
Nodes (3): CpuTimes, Log, Trace

### Community 69 - "ssh-tunnel"
Cohesion: 0.19
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 70 - "ProfileTab"
Cohesion: 0.28
Nodes (7): cipher(), decrypt(), encrypt(), random(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 71 - "adapter_label"
Cohesion: 0.22
Nodes (9): parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake(), TestVLESSConfig() (+1 more)

### Community 72 - "install-invitations.sh"
Cohesion: 0.22
Nodes (7): Setup, domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 74 - "stop-client.ps1"
Cohesion: 0.24
Nodes (6): Target, Apps, Awg, OpenFlux, Ssh, Vless

### Community 75 - "launch-scripts/postinstall"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 76 - "scripts/postinstall"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 77 - "package.sh"
Cohesion: 0.29
Nodes (8): add_address(), check_network(), configure_interface(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket(), set_dns(), VPN_V6

### Community 78 - "sign-update.sh"
Cohesion: 0.22
Nodes (3): State, unprotected_failure_does_not_claim_a_block(), Guard

### Community 79 - "build-diagnostics.ps1"
Cohesion: 0.31
Nodes (7): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy()

### Community 80 - "build-release.ps1"
Cohesion: 0.25
Nodes (8): zapret_check_keeps_strategy_section_in_place(), Access, GAP, HEADER, lang(), one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING, save_credentials()

### Community 81 - "uplinkBind"
Cohesion: 0.20
Nodes (6): Appearance, Settings, IdleReturn, INTERVALS, PAGE, SCENES

### Community 83 - "launch-scripts/postinstall"
Cohesion: 0.22
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 84 - "scripts/postinstall"
Cohesion: 0.24
Nodes (5): is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW(), launch()

### Community 85 - "package.sh"
Cohesion: 0.24
Nodes (6): FETCH, get(), MAX_BYTES, request(), subscription(), fetch()

### Community 86 - "sign-update.sh"
Cohesion: 0.31
Nodes (3): changed(), flag_invalid(), RowChange

### Community 87 - "network-service.ps1"
Cohesion: 0.25
Nodes (5): Editor, Source, Config, Current, Server

### Community 89 - "ssh-tunnel"
Cohesion: 0.39
Nodes (7): attach_running(), Container, Inventory, only_a_successful_empty_check_allows_installation(), Reply, unique_running(), script()

### Community 91 - "Profiles"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 92 - "package.sh"
Cohesion: 0.29
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 93 - "sign-update.sh"
Cohesion: 0.29
Nodes (7): GAP, HEIGHT, list(), PROFILE_HEIGHT, Rows, Profiles, Standard

### Community 94 - "sign-update.sh"
Cohesion: 0.25
Nodes (5): Demo, Connecting, Disconnecting, Offline, Online

### Community 95 - "build-diagnostics.ps1"
Cohesion: 0.36
Nodes (6): external_awg_commands_wait_for_confirmation(), Job, Reply, Service, service_details(), service_rows_fit_the_panel_and_align_statuses()

### Community 96 - "build-release.ps1"
Cohesion: 0.25
Nodes (7): Action, List, Remove, Restart, Start, Stop, Update

### Community 97 - "network-service.ps1"
Cohesion: 0.39
Nodes (8): Failure, Http, Local, Network, fetch(), interrupted_public_download_falls_back_and_restarts_progress(), live_github(), local()

### Community 98 - "openflux.ps1"
Cohesion: 0.33
Nodes (6): Signal, Failed, Offline, Online, Pending, Unknown

### Community 100 - "build-diagnostics.ps1"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 101 - "build-release.ps1"
Cohesion: 0.40
Nodes (5): ProfileTab, Cascade, Connection, Routing, Users

### Community 102 - "network-service.ps1"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

## Knowledge Gaps
- **111 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-mouseEntered`, `-mouseExited` (+106 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 597 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Client` connect `Picker` to `vpn.rs`, `vpn_service.rs`, `app_tunnel.rs`, `tunnel.rs`, `tray.rs`, `vpn_log.rs`, `askpass.rs`, `service_main`, `ServiceRequest`, `authorized_session`, `ssh-tunnel`, `exchange`, `AccessState`, `install-server.sh`, `stop-client.ps1`, `stop-client.ps1`, `build-release.ps1`, `openflux.ps1`, `sshvpn.local/net`?**
  _High betweenness centrality (0.070) - this node is a cross-community bridge._
- **Are the 16 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 16 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _111 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05355276907001045 - nodes in this community are weakly interconnected._
- **Why does `Desktop` connect `install-server.sh` to `ui.rs`, `Client`, `vpn_service.rs`, `ru_ranges.rs`, `app_tunnel.rs`, `tunnel.rs`, `tray.rs`, `vpn_log.rs`, `updater.rs`, `service_main`, `Picker`, `AccessChange`, `authorized_session`, `stop-client.ps1`, `ssh-tunnel`, `config.go`, `rkn-progress.py`, `AccessState`, `uplinkBind`, `stop-client.ps1`, `build-diagnostics.ps1`, `stop-client.ps1`, `install-invitations.sh`, `sign-update.sh`, `build-release.ps1`, `uplinkBind`, `ProfileTab`, `openflux.ps1`, `build-release.ps1`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._
- **Are the 74 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 74 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08032128514056225 - nodes in this community are weakly interconnected._