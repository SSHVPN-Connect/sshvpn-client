# Graph Report - sshvpn-client  (2026-12-24)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2147 nodes · 5820 edges · 100 communities (75 shown, 25 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 1072 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- vless.rs
- ru_ranges.rs
- .show
- ui.rs
- widgets.rs
- network.rs
- PreferredMethod
- app_tunnel.rs
- SSHQuickMenu
- vpn_service.rs
- awg_server.rs
- vpn.rs
- ui/tests.rs
- tools.rs
- .subscription_table
- invites.rs
- instance.rs
- text_color
- updater.rs
- muted
- InviteUi
- tunnel.rs
- running_apps.rs
- Mode
- .profile_body
- src/openflux.rs
- paint_notice
- vault.rs
- vpn_log.rs
- Client
- ui/openflux.rs
- socks_meter.rs
- services.py
- click
- Ipv4Addr
- with
- menu.rs
- serve_connection
- .start
- awg.py
- openflux.py
- testing.T
- home.rs
- service.c
- uplink_darwin.go
- awg.rs
- Desktop
- Desktop
- zapret_darwin.go
- vless.py
- ProfileSource
- main.go
- SavedProfile
- rotated
- AccessEntry
- Vpn
- vpn_common.rs
- super
- .zapret
- duration
- awg_import.rs
- CommandExt
- .quick_profiles
- mac/credentials.rs
- write
- traffic.rs
- SetupProgress
- instant
- io
- tools-zapret.ps1
- ServiceRequest
- elevation.rs
- settings.rs
- config.go
- .update_dialog
- site.js
- .start
- .home_route
- engine
- AccessChange
- Install
- read_packets
- uplinkBind
- ProfileTab
- install-invitations.sh
- install-server.sh
- package.sh
- sign-update.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 86 edges
2. `muted()` - 70 edges
3. `tr()` - 66 edges
4. `Client` - 65 edges
5. `text_color()` - 53 edges
6. `Desktop` - 48 edges
7. `layout_fixture()` - 45 edges
8. `rail()` - 40 edges
9. `accent()` - 33 edges
10. `Mode` - 32 edges

## Surprising Connections (you probably didn't know these)
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `sidebar_reverses_without_jumping()` --calls--> `sidebar_body()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `transition_eases_to_rest_and_respects_disabled_motion()` --calls--> `enter_progress()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`

## Communities (100 total, 25 thin omitted)

### Community 0 - "vless.rs"
Cohesion: 0.06
Nodes (61): announcement(), BAD, configuration(), download_as(), EMPTY, Feed, feed(), FETCH (+53 more)

### Community 1 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (43): AwgPeer, Ipv4Prefix, Ipv4Routing, MAX_APPS, MAX_ROUTES, RouteSite, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), apply() (+35 more)

### Community 2 - ".show"
Cohesion: 0.05
Nodes (39): zapret_check_keeps_strategy_section_in_place(), attach_running(), Check, Container, Inventory, only_a_successful_empty_check_allows_installation(), Reply, unique_running() (+31 more)

### Community 3 - "ui.rs"
Cohesion: 0.08
Nodes (28): accent(), accent_fill(), Appearance, border(), card(), route_summary(), draw_crown(), landscape() (+20 more)

### Community 4 - "widgets.rs"
Cohesion: 0.09
Nodes (45): action_note(), activity(), activity_icon(), animated_flag(), animated_modal(), badge(), busy_action(), Cells (+37 more)

### Community 5 - "network.rs"
Cohesion: 0.05
Nodes (23): claim(), ManagedChild, TunnelJob, AdapterCache, authorize(), disconnect(), engine(), err() (+15 more)

### Community 6 - "PreferredMethod"
Cohesion: 0.06
Nodes (33): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+25 more)

### Community 7 - "app_tunnel.rs"
Cohesion: 0.06
Nodes (14): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), Action (+6 more)

### Community 8 - "SSHQuickMenu"
Cohesion: 0.06
Nodes (28): SSHList, -isFlipped, SSHMenuButton, -acceptsFirstMouse, -hitTest, -mouseEntered, -mouseExited, -stylehover (+20 more)

### Community 9 - "vpn_service.rs"
Cohesion: 0.05
Nodes (19): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, console_process(), create_listener(), listener(), listener_acl(), MAX_REQUEST (+11 more)

### Community 10 - "awg_server.rs"
Cohesion: 0.09
Nodes (30): Action, Create, Rename, Revoke, Rotate, amnezia_link(), device_os(), Dialog (+22 more)

### Community 11 - "vpn.rs"
Cohesion: 0.06
Nodes (10): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name(), INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline() (+2 more)

### Community 12 - "ui/tests.rs"
Cohesion: 0.09
Nodes (31): background_install_merges_latest_profiles_and_keeps_selection(), check_routing_transition(), closing_modal_fades_and_blocks_the_page_until_finished(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), connection_labels_clear_the_switch_in_both_languages(), copy_full_error_without_dismissing(), crown_follows_saved_owner_across_protocols() (+23 more)

### Community 13 - "tools.rs"
Cohesion: 0.10
Nodes (24): check(), launch(), reach(), Report, Port, Sites, SiteReport, urls() (+16 more)

### Community 14 - ".subscription_table"
Cohesion: 0.12
Nodes (20): item(), list(), list_picker(), trigger(), local(), location_flag(), Desktop, compact_name() (+12 more)

### Community 15 - "invites.rs"
Cohesion: 0.10
Nodes (29): change_access(), check_network(), exchange(), generate(), HANDLER, Imported, invitation_accepts_combined_and_legacy_formats(), INVITATION_INSTALLER (+21 more)

### Community 16 - "instance.rs"
Cohesion: 0.08
Nodes (9): run_helper(), create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE, main() (+1 more)

### Community 17 - "text_color"
Cohesion: 0.12
Nodes (20): switch_dialog(), Desktop, routing_fields(), ru_exclusion_control(), server_icon(), distant_methods_pass_through_each_slot_and_clip_inside_panel(), english_share_and_bypass_render_in_english(), first_frame_keeps_app_colors_when_windows_reports_the_opposite_theme() (+12 more)

### Community 18 - "updater.rs"
Cohesion: 0.15
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 19 - "muted"
Cohesion: 0.18
Nodes (10): Desktop, select_application(), select_file(), localized_notice(), tr(), muted(), field(), field_label() (+2 more)

### Community 20 - "InviteUi"
Cohesion: 0.11
Nodes (14): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, InviteUi (+6 more)

### Community 21 - "tunnel.rs"
Cohesion: 0.13
Nodes (10): exchange_tracked(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy() (+2 more)

### Community 22 - "running_apps.rs"
Cohesion: 0.10
Nodes (15): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), prefer_bundled_helper_over_installed_copy(), add_unique(), contains() (+7 more)

### Community 23 - "Mode"
Cohesion: 0.09
Nodes (15): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, set_taskbar_identity() (+7 more)

### Community 24 - ".profile_body"
Cohesion: 0.17
Nodes (13): Desktop, method_preview(), route_description(), subtitle_follows_the_main_strip_with_a_one_pass_late_update(), only_direct_selection_moves_highlight(), segments(), selection_group(), SELECTION_SECONDS (+5 more)

### Community 25 - "src/openflux.rs"
Cohesion: 0.12
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 26 - "paint_notice"
Cohesion: 0.11
Nodes (11): Artwork, Assets, changed(), field_feedback(), flag_invalid(), mark_done(), RowChange, showing_done() (+3 more)

### Community 27 - "vault.rs"
Cohesion: 0.13
Nodes (17): Authentication, Key, Password, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), Login, migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext() (+9 more)

### Community 28 - "vpn_log.rs"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 30 - "ui/openflux.rs"
Cohesion: 0.16
Nodes (16): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, l(), linked() (+8 more)

### Community 31 - "socks_meter.rs"
Cohesion: 0.15
Nodes (4): Counts, loopback_counts_both_directions_and_releases_port(), Relay, Stream

### Community 32 - "services.py"
Cohesion: 0.16
Nodes (9): change(), containers(), create_replacement(), discover(), docker(), inventory(), manage(), update() (+1 more)

### Community 33 - "click"
Cohesion: 0.13
Nodes (19): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input() (+11 more)

### Community 34 - "Ipv4Addr"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 35 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 36 - "menu.rs"
Cohesion: 0.16
Nodes (14): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+6 more)

### Community 37 - "serve_connection"
Cohesion: 0.24
Nodes (7): authorized_session(), Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), service_main()

### Community 38 - ".start"
Cohesion: 0.17
Nodes (7): AdapterCache, AdapterConfig, forward(), Network, Local, Service, WindowsTunnel

### Community 40 - "awg.py"
Cohesion: 0.20
Nodes (11): client_config(), device_name(), fields(), install(), manage(), execute(), put(), sync() (+3 more)

### Community 41 - "openflux.py"
Cohesion: 0.19
Nodes (7): info(), install(), installer(), manage(), service(), flux_action(), Channel

### Community 42 - "testing.T"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 43 - "home.rs"
Cohesion: 0.12
Nodes (16): PowerState, Busy, Empty, Offline, Online, Demo, Connecting, Disconnecting (+8 more)

### Community 46 - "uplink_darwin.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 47 - "awg.rs"
Cohesion: 0.20
Nodes (7): command(), Connected, error(), Request, serve(), Tunnel, validate()

### Community 49 - "Desktop"
Cohesion: 0.21
Nodes (4): Desktop, UpdateJob, Check, Download

### Community 50 - "zapret_darwin.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 51 - "vless.py"
Cohesion: 0.24
Nodes (8): XrayTests, existing_link(), generate(), install(), link(), owned_state(), run(), validate()

### Community 52 - "ProfileSource"
Cohesion: 0.13
Nodes (15): detect_import(), first_import_source(), host_tabs_keep_ssh_login_but_import_never_receives_password(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless (+7 more)

### Community 53 - "main.go"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 54 - "SavedProfile"
Cohesion: 0.19
Nodes (10): local_peer(), Rotation, rotation_replay_preserves_profile_and_same_named_peer(), save_results(), credentials_and_editable_logins_are_distinct(), only_admin_with_credentials_can_be_added(), migrates_bom_profile_and_reopens_multiple_profiles(), Profiles (+2 more)

### Community 55 - "rotated"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 56 - "AccessEntry"
Cohesion: 0.15
Nodes (13): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, AccessState (+5 more)

### Community 57 - "Vpn"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 58 - "vpn_common.rs"
Cohesion: 0.17
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 59 - "super"
Cohesion: 0.13
Nodes (6): GAP, HEIGHT, PROFILE_HEIGHT, Rows, Profiles, Standard

### Community 60 - ".zapret"
Cohesion: 0.30
Nodes (9): lang(), outcome(), progress(), report_table(), strategy_table(), error_color(), paint(), mint() (+1 more)

### Community 61 - "duration"
Cohesion: 0.15
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 62 - "awg_import.rs"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 63 - "CommandExt"
Cohesion: 0.16
Nodes (8): FETCH, get(), MAX_BYTES, request(), subscription(), Command, CommandExt, fetch()

### Community 64 - ".quick_profiles"
Cohesion: 0.25
Nodes (3): popup(), Desktop, Picker

### Community 65 - "mac/credentials.rs"
Cohesion: 0.28
Nodes (7): cipher(), decrypt(), encrypt(), random(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 66 - "write"
Cohesion: 0.22
Nodes (7): Setup, domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 67 - "traffic.rs"
Cohesion: 0.28
Nodes (6): adapter_sample(), format_rate(), Meter, Rates, Sample, speed_units()

### Community 68 - "SetupProgress"
Cohesion: 0.20
Nodes (7): configure_server(), first_setup_installs_missing_components_and_manual_update_checks_versions(), setup_installer(), setup_progress_keeps_the_final_response(), setup_server(), SetupProgress, update_and_list()

### Community 70 - "io"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 71 - "tools-zapret.ps1"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 72 - "ServiceRequest"
Cohesion: 0.22
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 73 - "elevation.rs"
Cohesion: 0.24
Nodes (6): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW(), launch()

### Community 74 - "settings.rs"
Cohesion: 0.22
Nodes (5): IdleReturn, INTERVALS, PAGE, SCENES, settings_gallery_applies_and_restores_appearance()

### Community 75 - "config.go"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 77 - "site.js"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 79 - ".home_route"
Cohesion: 0.53
Nodes (5): Route, Empty, Flux, Native, Ssh

### Community 81 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 82 - "Install"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 85 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **102 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-mouseEntered`, `-mouseExited` (+97 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 546 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `SavedProfile` to `vless.rs`, `ru_ranges.rs`, `.show`, `PreferredMethod`, `awg_server.rs`, `tools.rs`, `.subscription_table`, `invites.rs`, `text_color`, `muted`, `tunnel.rs`, `Mode`, `.profile_body`, `vault.rs`, `Client`, `ui/openflux.rs`, `menu.rs`, `Desktop`, `AccessEntry`, `SetupProgress`, `.start`, `engine`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 14 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 14 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _102 weakly-connected nodes found - possible missing edges._
- **Should `vless.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.056669339748730285 - nodes in this community are weakly interconnected._
- **Why does `Desktop` connect `Desktop` to `vless.rs`, `ru_ranges.rs`, `.show`, `ui.rs`, `PreferredMethod`, `app_tunnel.rs`, `awg_server.rs`, `ui/tests.rs`, `tools.rs`, `instance.rs`, `InviteUi`, `.profile_body`, `paint_notice`, `Client`, `ui/openflux.rs`, `click`, `menu.rs`, `home.rs`, `Desktop`, `ProfileSource`, `SavedProfile`, `SetupProgress`, `.update_dialog`, `.start`, `ProfileTab`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Are the 64 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 64 INFERRED edges - model-reasoned connections that need verification._
- **Should `ru_ranges.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05824561403508772 - nodes in this community are weakly interconnected._