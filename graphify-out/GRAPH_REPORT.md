# Graph Report - sshvpn-client  (2026-12-24)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2134 nodes · 5781 edges · 110 communities (86 shown, 24 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 1057 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- vless.rs
- ru_ranges.rs
- ui/tests.rs
- widgets.rs
- SavedProfile
- SSHQuickMenu
- tr
- InviteUi
- muted
- vpn.rs
- network.rs
- invites.rs
- .paint_home
- tunnel.rs
- updater.rs
- ui/openflux.rs
- vpn_service.rs
- ui.rs
- .show
- vpn_log.rs
- Mode
- app_tunnel.rs
- Client
- src/openflux.rs
- PreferredMethod
- Desktop
- CommandExt
- services.py
- socks_meter.rs
- tools.rs
- Ipv4Addr
- vault.rs
- tray.rs
- motion_enabled
- instance.rs
- with
- Check
- serve_connection
- menu.rs
- awg.rs
- running_apps.rs
- awg.py
- .editor
- openflux.py
- testing.T
- profiles.rs
- service.c
- uplink_darwin.go
- Desktop
- item
- zapret_darwin.go
- vless.py
- home.rs
- SetupProgress
- main.go
- rotated
- write
- Vpn
- WindowsTunnel
- text_color
- vpn_common.rs
- .attach_method
- awg_import.rs
- instant
- ProfileSource
- elevation.rs
- mac/credentials.rs
- main
- .zapret
- profile_subtitle
- traffic.rs
- duration
- pathbuf
- ServiceRequest
- tools-zapret.ps1
- askpass.rs
- server_access.rs
- src/credentials.rs
- service_main
- settings.rs
- config.go
- .quick_methods
- site.js
- .home_route
- ui/selection.rs
- .start
- AccessChange
- AccessState
- Install
- uplinkBind
- authorized_session
- .choose_awg_file
- ProfileTab
- forward_logs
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

## Communities (110 total, 24 thin omitted)

### Community 0 - "vless.rs"
Cohesion: 0.05
Nodes (62): FETCH, get(), MAX_BYTES, request(), subscription(), fetch(), announcement(), BAD (+54 more)

### Community 1 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (42): Ipv4Prefix, Ipv4Routing, MAX_ROUTES, RouteSite, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), apply(), Batch, Catalog (+34 more)

### Community 2 - "ui/tests.rs"
Cohesion: 0.06
Nodes (52): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input() (+44 more)

### Community 3 - "widgets.rs"
Cohesion: 0.09
Nodes (49): action_note(), activity(), activity_icon(), animated_flag(), badge(), busy_action(), Cells, control() (+41 more)

### Community 4 - "SavedProfile"
Cohesion: 0.09
Nodes (35): Action, Create, Rename, Revoke, Rotate, amnezia_link(), device_os(), Dialog (+27 more)

### Community 5 - "SSHQuickMenu"
Cohesion: 0.06
Nodes (28): SSHList, -isFlipped, SSHMenuButton, -acceptsFirstMouse, -hitTest, -mouseEntered, -mouseExited, -stylehover (+20 more)

### Community 6 - "tr"
Cohesion: 0.12
Nodes (23): Desktop, method_preview(), route_description(), route_summary(), subtitle_follows_the_main_strip_with_a_one_pass_late_update(), tr(), Desktop, routing_fields() (+15 more)

### Community 7 - "InviteUi"
Cohesion: 0.08
Nodes (21): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, Completion (+13 more)

### Community 8 - "muted"
Cohesion: 0.15
Nodes (25): accent(), accent_fill(), border(), card(), landscape(), power(), scenery(), hover_color() (+17 more)

### Community 9 - "vpn.rs"
Cohesion: 0.05
Nodes (9): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout(), read_packets(), Traffic (+1 more)

### Community 10 - "network.rs"
Cohesion: 0.08
Nodes (19): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), interface_bytes() (+11 more)

### Community 11 - "invites.rs"
Cohesion: 0.09
Nodes (34): AccessEntry, change_access(), check_network(), configure_server(), exchange(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER (+26 more)

### Community 12 - ".paint_home"
Cohesion: 0.10
Nodes (15): hit(), local(), Desktop, paint(), emoji_svg(), latency_color(), latency_label(), name_text() (+7 more)

### Community 13 - "tunnel.rs"
Cohesion: 0.13
Nodes (12): exchange_tracked(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy() (+4 more)

### Community 14 - "updater.rs"
Cohesion: 0.15
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 15 - "ui/openflux.rs"
Cohesion: 0.12
Nodes (18): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, l(), linked() (+10 more)

### Community 16 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 17 - "ui.rs"
Cohesion: 0.09
Nodes (8): Artwork, draw_crown(), HOVER_DURATION, localized_notice(), paint_notice(), Toast, TOAST_LIFETIME, TOAST_MOTION

### Community 18 - ".show"
Cohesion: 0.14
Nodes (16): server_icon(), Action, List, Remove, Restart, Start, Stop, Update (+8 more)

### Community 19 - "vpn_log.rs"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 20 - "Mode"
Cohesion: 0.11
Nodes (14): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, set_taskbar_identity() (+6 more)

### Community 21 - "app_tunnel.rs"
Cohesion: 0.15
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), browsing_another_profile_keeps_the_last_quick_connection_target()

### Community 23 - "src/openflux.rs"
Cohesion: 0.14
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 24 - "PreferredMethod"
Cohesion: 0.14
Nodes (17): Profiles, SavedProfile, PreferredMethod, LinkedSsh, Native, OpenFlux, ConnectionMethod, Flux (+9 more)

### Community 25 - "Desktop"
Cohesion: 0.14
Nodes (6): Assets, Desktop, UpdateJob, Check, Download, windows_allows_motion()

### Community 26 - "CommandExt"
Cohesion: 0.10
Nodes (5): claim(), Command, CommandExt, ManagedChild, TunnelJob

### Community 27 - "services.py"
Cohesion: 0.16
Nodes (9): change(), containers(), create_replacement(), discover(), docker(), inventory(), manage(), update() (+1 more)

### Community 28 - "socks_meter.rs"
Cohesion: 0.15
Nodes (4): Counts, loopback_counts_both_directions_and_releases_port(), Relay, Stream

### Community 29 - "tools.rs"
Cohesion: 0.14
Nodes (15): urls(), installed_dir(), best(), controls(), ControlSample, diagnostic_sites(), load(), rank_strategies() (+7 more)

### Community 30 - "Ipv4Addr"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 31 - "vault.rs"
Cohesion: 0.16
Nodes (13): invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles, ServerMethods, ssh() (+5 more)

### Community 32 - "tray.rs"
Cohesion: 0.11
Nodes (6): Action, Quit, hide(), restore(), Tray, visible()

### Community 33 - "motion_enabled"
Cohesion: 0.15
Nodes (11): changed(), field_feedback(), flag_invalid(), mark_done(), RowChange, showing_done(), transition_eases_to_rest_and_respects_disabled_motion(), animated_modal() (+3 more)

### Community 34 - "instance.rs"
Cohesion: 0.12
Nodes (4): create_event(), create_event_with_descriptor(), Listener, SYNCHRONIZE

### Community 35 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 36 - "Check"
Cohesion: 0.15
Nodes (8): attach_running(), Check, Container, Inventory, only_a_successful_empty_check_allows_installation(), Reply, unique_running(), script()

### Community 37 - "serve_connection"
Cohesion: 0.22
Nodes (6): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), STOP

### Community 38 - "menu.rs"
Cohesion: 0.16
Nodes (14): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+6 more)

### Community 40 - "awg.rs"
Cohesion: 0.17
Nodes (7): command(), Connected, error(), Request, serve(), Tunnel, validate()

### Community 41 - "running_apps.rs"
Cohesion: 0.16
Nodes (9): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+1 more)

### Community 42 - "awg.py"
Cohesion: 0.20
Nodes (11): client_config(), device_name(), fields(), install(), manage(), execute(), put(), sync() (+3 more)

### Community 43 - ".editor"
Cohesion: 0.25
Nodes (3): Desktop, host_tabs_keep_ssh_login_but_import_never_receives_password(), lang()

### Community 44 - "openflux.py"
Cohesion: 0.19
Nodes (7): info(), install(), installer(), manage(), service(), flux_action(), Channel

### Community 45 - "testing.T"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 46 - "profiles.rs"
Cohesion: 0.15
Nodes (11): credentials_and_editable_logins_are_distinct(), only_admin_with_credentials_can_be_added(), Authentication, Key, Password, AwgPeer, MAX_APPS, migrates_bom_profile_and_reopens_multiple_profiles() (+3 more)

### Community 49 - "uplink_darwin.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 50 - "Desktop"
Cohesion: 0.21
Nodes (3): Desktop, Method, Profile

### Community 51 - "item"
Cohesion: 0.21
Nodes (12): GAP, HEIGHT, item(), list(), list_picker(), popup(), PROFILE_HEIGHT, Rows (+4 more)

### Community 52 - "zapret_darwin.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 53 - "vless.py"
Cohesion: 0.24
Nodes (8): XrayTests, existing_link(), generate(), install(), link(), owned_state(), run(), validate()

### Community 54 - "home.rs"
Cohesion: 0.13
Nodes (15): PowerState, Busy, Empty, Offline, Online, Demo, Connecting, Disconnecting (+7 more)

### Community 55 - "SetupProgress"
Cohesion: 0.16
Nodes (4): setup_progress_keeps_the_final_response(), setup_server(), SetupProgress, Form

### Community 56 - "main.go"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 57 - "rotated"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 58 - "write"
Cohesion: 0.17
Nodes (8): Setup, Tools, domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 59 - "Vpn"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 60 - "WindowsTunnel"
Cohesion: 0.19
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 61 - "text_color"
Cohesion: 0.32
Nodes (9): switch_dialog(), compact_name(), footer_keeps_primary_on_the_right_and_wraps_without_overflow(), text_color(), action_row(), dialog_frame(), dialog_title(), pill() (+1 more)

### Community 62 - "vpn_common.rs"
Cohesion: 0.17
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 63 - ".attach_method"
Cohesion: 0.30
Nodes (6): attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile

### Community 64 - "awg_import.rs"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 65 - "instant"
Cohesion: 0.21
Nodes (8): check(), launch(), reach(), Report, Port, Sites, SiteReport, single_port()

### Community 66 - "ProfileSource"
Cohesion: 0.16
Nodes (12): detect_import(), first_import_source(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless, Invite (+4 more)

### Community 67 - "elevation.rs"
Cohesion: 0.18
Nodes (7): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW(), Desktop, launch()

### Community 68 - "mac/credentials.rs"
Cohesion: 0.28
Nodes (7): cipher(), decrypt(), encrypt(), random(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 69 - "main"
Cohesion: 0.22
Nodes (4): installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, main(), set_window_icons()

### Community 70 - ".zapret"
Cohesion: 0.37
Nodes (7): lang(), outcome(), progress(), report_table(), strategy_table(), error_color(), mint()

### Community 71 - "profile_subtitle"
Cohesion: 0.19
Nodes (9): profile_subtitle(), Subtitle, SubtitleSlide, Technology, Awg, OpenFlux, Ssh, Vless (+1 more)

### Community 72 - "traffic.rs"
Cohesion: 0.28
Nodes (6): adapter_sample(), format_rate(), Meter, Rates, Sample, speed_units()

### Community 74 - "pathbuf"
Cohesion: 0.26
Nodes (6): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), prefer_bundled_helper_over_installed_copy()

### Community 75 - "ServiceRequest"
Cohesion: 0.20
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 76 - "tools-zapret.ps1"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 77 - "askpass.rs"
Cohesion: 0.20
Nodes (4): configure(), ENDPOINT, run_helper(), TOKEN

### Community 78 - "server_access.rs"
Cohesion: 0.24
Nodes (7): Access, GAP, HEADER, one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING, save_credentials(), section_title()

### Community 79 - "src/credentials.rs"
Cohesion: 0.24
Nodes (3): decrypt(), encrypt(), transform()

### Community 80 - "service_main"
Cohesion: 0.24
Nodes (9): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), report(), run(), service_main(), service_pid() (+1 more)

### Community 81 - "settings.rs"
Cohesion: 0.22
Nodes (5): Appearance, IdleReturn, INTERVALS, PAGE, SCENES

### Community 82 - "config.go"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 84 - "site.js"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 86 - ".home_route"
Cohesion: 0.43
Nodes (5): Route, Empty, Flux, Native, Ssh

### Community 87 - "ui/selection.rs"
Cohesion: 0.47
Nodes (3): selection_progress(), SELECTION_SECONDS, SelectionMotion

### Community 88 - ".start"
Cohesion: 0.47
Nodes (4): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterConfig, available_name()

### Community 89 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 90 - "AccessState"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 91 - "Install"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 95 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **102 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-mouseEntered`, `-mouseExited` (+97 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 543 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `Desktop` to `vless.rs`, `ru_ranges.rs`, `ui/tests.rs`, `SavedProfile`, `tr`, `InviteUi`, `muted`, `ui/openflux.rs`, `ui.rs`, `Client`, `tray.rs`, `instance.rs`, `Check`, `menu.rs`, `Desktop`, `home.rs`, `SetupProgress`, `write`, `ProfileSource`, `profile_subtitle`, `server_access.rs`, `settings.rs`, `.home_route`, `ProfileTab`?**
  _High betweenness centrality (0.080) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 13 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _102 weakly-connected nodes found - possible missing edges._
- **Should `vless.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.051839464882943144 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `SavedProfile` to `vless.rs`, `ru_ranges.rs`, `tr`, `InviteUi`, `invites.rs`, `.paint_home`, `tunnel.rs`, `ui/openflux.rs`, `.show`, `Mode`, `Client`, `PreferredMethod`, `Desktop`, `vault.rs`, `Check`, `menu.rs`, `.editor`, `profiles.rs`, `SetupProgress`, `text_color`, `instant`, `server_access.rs`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Are the 63 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 63 INFERRED edges - model-reasoned connections that need verification._
- **Should `ru_ranges.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06237424547283702 - nodes in this community are weakly interconnected._