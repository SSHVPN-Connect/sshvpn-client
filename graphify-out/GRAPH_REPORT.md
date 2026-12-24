# Graph Report - sshvpn-client  (2026-12-24)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2117 nodes · 5737 edges · 116 communities (88 shown, 28 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 1055 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- ui/tests.rs
- src/openflux.rs
- widgets.rs
- ru_ranges.rs
- text_color
- awg_server.rs
- SSHQuickMenu
- ui.rs
- vpn.rs
- PreferredMethod
- .show
- vpn_service.rs
- Ipv4Routing
- .profile_body
- xray.rs
- invites.rs
- .subscription_table
- Mode
- tunnel.rs
- app_tunnel.rs
- Client
- muted
- vpn_log.rs
- network.rs
- ui/openflux.rs
- SetupProgress
- updater.rs
- SavedProfile
- tools.rs
- services.py
- Ipv4Addr
- tray.rs
- with
- services.rs
- running_apps.rs
- home.rs
- json
- menu.rs
- .zapret
- .start
- Desktop
- awg.rs
- instance.rs
- testing.T
- vless/tests.rs
- .show
- vless.rs
- uplink_darwin.go
- serve_connection
- service.c
- zapret_darwin.go
- AccessEntry
- main.go
- awg.py
- vless.py
- profiles.rs
- rotated
- Vpn
- duration
- vpn_common.rs
- ProfileSource
- lang
- awg_import.rs
- InviteUi
- mac/credentials.rs
- Listener
- write
- profile_subtitle
- Desktop
- traffic.rs
- io
- Check
- tools-zapret.ps1
- Session
- resources.rs
- Latency
- ServiceRequest
- src/credentials.rs
- elevation.rs
- service_main
- http.rs
- settings.rs
- discovery.rs
- config.go
- .quick_methods
- site.js
- dropdown.rs
- open_invitation
- ui/selection.rs
- .home_route
- Signal
- fetch
- AccessChange
- Install
- read_packets
- uplinkBind
- authorized_session
- ProfileTab
- install-invitations.sh
- install-server.sh
- package.sh
- sign-update.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 85 edges
2. `muted()` - 69 edges
3. `Client` - 65 edges
4. `tr()` - 65 edges
5. `text_color()` - 52 edges
6. `Desktop` - 48 edges
7. `layout_fixture()` - 44 edges
8. `rail()` - 40 edges
9. `accent()` - 33 edges
10. `Mode` - 32 edges

## Surprising Connections (you probably didn't know these)
- `switch_dialog_requires_explicit_confirmation()` --calls--> `switch_dialog()`  [INFERRED]
  src/ui/home/tests.rs → src/ui/home.rs
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `sidebar_reverses_without_jumping()` --calls--> `sidebar_body()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`

## Communities (116 total, 28 thin omitted)

### Community 0 - "ui/tests.rs"
Cohesion: 0.06
Nodes (53): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input() (+45 more)

### Community 1 - "src/openflux.rs"
Cohesion: 0.06
Nodes (19): configure(), ENDPOINT, run_helper(), TOKEN, BAD, Config, example(), HIDDEN (+11 more)

### Community 2 - "widgets.rs"
Cohesion: 0.09
Nodes (45): field_feedback(), action_note(), activity(), activity_icon(), animated_flag(), badge(), busy_action(), Cells (+37 more)

### Community 3 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (24): claim(), Command, CommandExt, ManagedChild, TunnelJob, Ipv4Prefix, download(), FALLBACK_SOURCE (+16 more)

### Community 4 - "text_color"
Cohesion: 0.12
Nodes (27): accent(), accent_fill(), border(), card(), route_summary(), trigger(), landscape(), power() (+19 more)

### Community 5 - "awg_server.rs"
Cohesion: 0.08
Nodes (34): Action, Create, Rename, Revoke, Rotate, amnezia_link(), device_os(), Dialog (+26 more)

### Community 6 - "SSHQuickMenu"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 7 - "ui.rs"
Cohesion: 0.07
Nodes (15): Artwork, Assets, draw_crown(), HOVER_DURATION, localized_notice(), changed(), flag_invalid(), mark_done() (+7 more)

### Community 8 - "vpn.rs"
Cohesion: 0.06
Nodes (10): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name(), INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline() (+2 more)

### Community 9 - "PreferredMethod"
Cohesion: 0.10
Nodes (23): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+15 more)

### Community 10 - ".show"
Cohesion: 0.13
Nodes (20): method_preview(), switch_dialog(), Desktop, routing_fields(), ru_exclusion_control(), section_title(), server_icon(), english_share_and_bypass_render_in_english() (+12 more)

### Community 11 - "vpn_service.rs"
Cohesion: 0.06
Nodes (10): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+2 more)

### Community 12 - "Ipv4Routing"
Cohesion: 0.14
Nodes (22): Ipv4Routing, MAX_ROUTES, RouteSite, apply(), Batch, Catalog, catalog(), dns_site() (+14 more)

### Community 13 - ".profile_body"
Cohesion: 0.14
Nodes (10): Desktop, route_description(), segments(), selection_group(), distant_methods_pass_through_each_slot_and_clip_inside_panel(), outgoing_screen_moves_without_live_controls_or_overlapping_content(), Desktop, rounded() (+2 more)

### Community 14 - "xray.rs"
Cohesion: 0.16
Nodes (19): imports_links_and_lists(), auto_group_skips_dead_members_and_respects_stop(), Bridge, configuration(), entry(), fields(), https(), imports_group_without_provider_side_effects() (+11 more)

### Community 15 - "invites.rs"
Cohesion: 0.11
Nodes (25): change_access(), check_network(), exchange(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER, INVITATION_INSTALLER, INVITATIONS_MISSING (+17 more)

### Community 16 - ".subscription_table"
Cohesion: 0.15
Nodes (15): local(), Desktop, compact_name(), emoji_svg(), latency_color(), latency_label(), name_text(), name_tip() (+7 more)

### Community 17 - "Mode"
Cohesion: 0.09
Nodes (16): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+8 more)

### Community 18 - "tunnel.rs"
Cohesion: 0.13
Nodes (9): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+1 more)

### Community 19 - "app_tunnel.rs"
Cohesion: 0.13
Nodes (8): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), browsing_another_profile_keeps_the_last_quick_connection_target()

### Community 21 - "muted"
Cohesion: 0.19
Nodes (8): Desktop, select_application(), select_file(), tr(), muted(), detail_row(), field(), field_label()

### Community 22 - "vpn_log.rs"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 23 - "network.rs"
Cohesion: 0.12
Nodes (14): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+6 more)

### Community 24 - "ui/openflux.rs"
Cohesion: 0.16
Nodes (16): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, l(), linked() (+8 more)

### Community 25 - "SetupProgress"
Cohesion: 0.10
Nodes (10): configure_server(), exchange_tracked(), setup_progress_keeps_the_final_response(), setup_server(), SetupProgress, update_and_list(), prepare(), all_server_transports_have_client_support() (+2 more)

### Community 26 - "updater.rs"
Cohesion: 0.18
Nodes (23): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), interrupted_public_download_falls_back_and_restarts_progress() (+15 more)

### Community 27 - "SavedProfile"
Cohesion: 0.16
Nodes (15): SavedProfile, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), Login, migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles (+7 more)

### Community 28 - "tools.rs"
Cohesion: 0.15
Nodes (15): urls(), best(), controls(), ControlSample, diagnostic_sites(), load(), rank_strategies(), render_both_screens() (+7 more)

### Community 29 - "services.py"
Cohesion: 0.16
Nodes (9): change(), containers(), create_replacement(), discover(), docker(), inventory(), manage(), update() (+1 more)

### Community 30 - "Ipv4Addr"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 31 - "tray.rs"
Cohesion: 0.11
Nodes (6): Action, Quit, hide(), restore(), Tray, visible()

### Community 32 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 33 - "services.rs"
Cohesion: 0.15
Nodes (13): Action, List, Remove, Restart, Start, Stop, Update, Job (+5 more)

### Community 34 - "running_apps.rs"
Cohesion: 0.15
Nodes (9): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+1 more)

### Community 35 - "home.rs"
Cohesion: 0.10
Nodes (16): PowerState, Busy, Empty, Offline, Online, Demo, Connecting, Disconnecting (+8 more)

### Community 37 - "json"
Cohesion: 0.22
Nodes (7): info(), install(), installer(), manage(), service(), flux_action(), Channel

### Community 38 - "menu.rs"
Cohesion: 0.16
Nodes (12): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+4 more)

### Community 39 - ".zapret"
Cohesion: 0.23
Nodes (11): lang(), outcome(), progress(), report_table(), strategy_table(), item(), list_picker(), popup() (+3 more)

### Community 40 - ".start"
Cohesion: 0.18
Nodes (7): AdapterCache, AdapterConfig, forward(), Network, Local, Service, WindowsTunnel

### Community 41 - "Desktop"
Cohesion: 0.18
Nodes (4): Desktop, UpdateJob, Check, Download

### Community 42 - "awg.rs"
Cohesion: 0.19
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 43 - "instance.rs"
Cohesion: 0.12
Nodes (3): create_event(), create_event_with_descriptor(), SYNCHRONIZE

### Community 44 - "testing.T"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 45 - "vless/tests.rs"
Cohesion: 0.20
Nodes (15): announcement(), feed(), prepare_with(), selected_link(), Child, encrypted_json_subscription_selects_a_group(), loopback_vless_data_transfer(), probe_requires_authenticated_vless_and_http_204() (+7 more)

### Community 46 - ".show"
Cohesion: 0.17
Nodes (9): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, last_connection_uses_moscow_time_across_day_boundaries() (+1 more)

### Community 47 - "vless.rs"
Cohesion: 0.22
Nodes (15): BAD, configuration(), EMPTY, FETCH, Node, parse(), probe(), response_ms() (+7 more)

### Community 48 - "uplink_darwin.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 49 - "serve_connection"
Cohesion: 0.29
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 51 - "zapret_darwin.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 52 - "AccessEntry"
Cohesion: 0.14
Nodes (13): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, AccessState (+5 more)

### Community 53 - "main.go"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 54 - "awg.py"
Cohesion: 0.28
Nodes (10): client_config(), device_name(), fields(), install(), manage(), execute(), put(), sync() (+2 more)

### Community 55 - "vless.py"
Cohesion: 0.26
Nodes (8): XrayTests, existing_link(), generate(), install(), link(), owned_state(), run(), validate()

### Community 56 - "profiles.rs"
Cohesion: 0.15
Nodes (10): credentials_and_editable_logins_are_distinct(), only_admin_with_credentials_can_be_added(), Authentication, Key, Password, AwgPeer, MAX_APPS, migrates_bom_profile_and_reopens_multiple_profiles() (+2 more)

### Community 57 - "rotated"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 58 - "Vpn"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 60 - "duration"
Cohesion: 0.19
Nodes (8): check(), launch(), reach(), Report, Port, Sites, SiteReport, single_port()

### Community 61 - "vpn_common.rs"
Cohesion: 0.17
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 62 - "ProfileSource"
Cohesion: 0.15
Nodes (13): detect_import(), first_import_source(), host_tabs_keep_ssh_login_but_import_never_receives_password(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless (+5 more)

### Community 63 - "lang"
Cohesion: 0.19
Nodes (10): zapret_check_keeps_strategy_section_in_place(), Access, GAP, HEADER, lang(), one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING, save_credentials() (+2 more)

### Community 64 - "awg_import.rs"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 65 - "InviteUi"
Cohesion: 0.21
Nodes (5): InviteUi, Operation, Import, Manage, Share

### Community 66 - "mac/credentials.rs"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 67 - "Listener"
Cohesion: 0.21
Nodes (3): installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener

### Community 68 - "write"
Cohesion: 0.22
Nodes (7): Setup, domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 69 - "profile_subtitle"
Cohesion: 0.21
Nodes (9): profile_subtitle(), Subtitle, subtitle_follows_the_main_strip_with_a_one_pass_late_update(), SubtitleSlide, Technology, Awg, OpenFlux, Ssh (+1 more)

### Community 71 - "traffic.rs"
Cohesion: 0.28
Nodes (6): adapter_sample(), format_rate(), Meter, Rates, Sample, speed_units()

### Community 74 - "tools-zapret.ps1"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 76 - "resources.rs"
Cohesion: 0.31
Nodes (7): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy()

### Community 77 - "Latency"
Cohesion: 0.29
Nodes (5): Key, Latency, ProbeEvent, Done, Started

### Community 78 - "ServiceRequest"
Cohesion: 0.22
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 79 - "src/credentials.rs"
Cohesion: 0.24
Nodes (3): decrypt(), encrypt(), transform()

### Community 80 - "elevation.rs"
Cohesion: 0.24
Nodes (6): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW(), launch()

### Community 81 - "service_main"
Cohesion: 0.24
Nodes (9): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), report(), run(), service_main(), service_pid() (+1 more)

### Community 82 - "http.rs"
Cohesion: 0.24
Nodes (7): FETCH, get(), MAX_BYTES, request(), subscription(), fetch(), download_as()

### Community 83 - "settings.rs"
Cohesion: 0.22
Nodes (5): Appearance, IdleReturn, INTERVALS, PAGE, SCENES

### Community 84 - "discovery.rs"
Cohesion: 0.33
Nodes (7): attach_running(), Container, Inventory, only_a_successful_empty_check_allows_installation(), Reply, unique_running(), script()

### Community 85 - "config.go"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 87 - "site.js"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 88 - "dropdown.rs"
Cohesion: 0.29
Nodes (7): GAP, HEIGHT, list(), PROFILE_HEIGHT, Rows, Profiles, Standard

### Community 90 - "open_invitation"
Cohesion: 0.43
Nodes (6): invitation_accepts_combined_and_legacy_formats(), needs_legacy_code(), open_invitation(), open_ticket(), seal(), Ticket

### Community 91 - "ui/selection.rs"
Cohesion: 0.38
Nodes (4): only_direct_selection_moves_highlight(), selection_progress(), SELECTION_SECONDS, SelectionMotion

### Community 92 - ".home_route"
Cohesion: 0.53
Nodes (5): Route, Empty, Flux, Native, Ssh

### Community 93 - "Signal"
Cohesion: 0.33
Nodes (6): Signal, Failed, Offline, Online, Pending, Unknown

### Community 94 - "fetch"
Cohesion: 0.60
Nodes (6): Failure, Http, Local, Network, fetch(), local()

### Community 96 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 97 - "Install"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 101 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **100 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+95 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 544 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **28 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `SavedProfile` to `awg_server.rs`, `PreferredMethod`, `.show`, `Ipv4Routing`, `invites.rs`, `.subscription_table`, `Mode`, `tunnel.rs`, `Client`, `muted`, `ui/openflux.rs`, `SetupProgress`, `services.rs`, `menu.rs`, `Desktop`, `vless/tests.rs`, `vless.rs`, `AccessEntry`, `profiles.rs`, `duration`, `lang`, `Check`, `Latency`, `discovery.rs`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 13 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _100 weakly-connected nodes found - possible missing edges._
- **Should `ui/tests.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06331976481230213 - nodes in this community are weakly interconnected._
- **Why does `Desktop` connect `Desktop` to `ui/tests.rs`, `ru_ranges.rs`, `text_color`, `awg_server.rs`, `ui.rs`, `Ipv4Routing`, `.profile_body`, `Client`, `ui/openflux.rs`, `SetupProgress`, `SavedProfile`, `tools.rs`, `tray.rs`, `home.rs`, `menu.rs`, `ProfileSource`, `lang`, `InviteUi`, `Listener`, `profile_subtitle`, `Check`, `Latency`, `settings.rs`, `ProfileTab`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._
- **Are the 63 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 63 INFERRED edges - model-reasoned connections that need verification._
- **Should `src/openflux.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.055299539170506916 - nodes in this community are weakly interconnected._