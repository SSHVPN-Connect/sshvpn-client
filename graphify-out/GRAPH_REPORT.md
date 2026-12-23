# Graph Report - sshvpn-client  (2026-12-23)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2072 nodes · 5588 edges · 100 communities (79 shown, 21 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 1020 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- json
- ru_ranges.rs
- home.rs
- muted
- Mode
- updater.rs
- SSHQuickMenu
- vpn.rs
- widgets.rs
- super
- .profile_body
- tools.rs
- invites.rs
- network.rs
- Client
- .start
- vpn_service.rs
- motion_enabled
- tr
- app_tunnel.rs
- tunnel.rs
- .subscription_table
- ui/tests.rs
- src/openflux.rs
- client.rs
- vpn_log.rs
- ui/openflux.rs
- socks_meter.rs
- services.rs
- SavedProfile
- .show
- click
- vault.rs
- .show
- ui.rs
- Ipv4Addr
- xray.rs
- with
- serve_connection
- awg.rs
- mod.rs
- awg_import.rs
- menu.rs
- testing.T
- .show
- uplink_darwin.go
- vless/tests.rs
- zapret_darwin.go
- tray.rs
- main.go
- instance.rs
- vless.rs
- Listener
- duration
- AccessEntry
- instant
- .update
- Bridge
- mac/credentials.rs
- SetupProgress
- InviteUi
- write
- Desktop
- CommandExt
- Latency
- ServiceRequest
- popup
- io
- tools-zapret.ps1
- tunnel_job.rs
- elevation.rs
- service_main
- config.go
- Signal
- site.js
- Artwork
- .draw
- server_access.rs
- AccessChange
- UpdateJob
- Install
- .parameters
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
1. `SavedProfile` - 80 edges
2. `muted()` - 67 edges
3. `Client` - 65 edges
4. `tr()` - 63 edges
5. `text_color()` - 51 edges
6. `Desktop` - 46 edges
7. `layout_fixture()` - 43 edges
8. `rail()` - 39 edges
9. `Mode` - 32 edges
10. `accent()` - 31 edges

## Surprising Connections (you probably didn't know these)
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `sidebar_reverses_without_jumping()` --calls--> `sidebar_body()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`

## Communities (100 total, 21 thin omitted)

### Community 0 - "json"
Cohesion: 0.05
Nodes (32): authorized(), main(), client_config(), fields(), install(), manage(), execute(), put() (+24 more)

### Community 1 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (43): AwgPeer, Ipv4Prefix, Ipv4Routing, MAX_APPS, MAX_ROUTES, RouteSite, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), apply() (+35 more)

### Community 2 - "home.rs"
Cohesion: 0.05
Nodes (32): PowerState, Busy, Empty, Offline, Online, Demo, Connecting, Disconnecting (+24 more)

### Community 3 - "muted"
Cohesion: 0.12
Nodes (36): lang(), outcome(), progress(), report_table(), strategy_table(), accent(), accent_fill(), border() (+28 more)

### Community 4 - "Mode"
Cohesion: 0.05
Nodes (40): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+32 more)

### Community 5 - "updater.rs"
Cohesion: 0.06
Nodes (44): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), prefer_bundled_helper_over_installed_copy(), add_unique(), contains() (+36 more)

### Community 6 - "SSHQuickMenu"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 7 - "vpn.rs"
Cohesion: 0.05
Nodes (14): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name(), INVITED_VPN_COMMAND, ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), new_adapter_id(), OWNER_VPN_COMMAND, powershell() (+6 more)

### Community 8 - "widgets.rs"
Cohesion: 0.13
Nodes (36): action_note(), activity(), activity_icon(), animated_flag(), busy_action(), Cells, control(), danger_action() (+28 more)

### Community 9 - "super"
Cohesion: 0.06
Nodes (24): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+16 more)

### Community 10 - ".profile_body"
Cohesion: 0.13
Nodes (18): icon(), profile_share_button(), Desktop, method_preview(), route_description(), only_direct_selection_moves_highlight(), segments(), selection_group() (+10 more)

### Community 11 - "tools.rs"
Cohesion: 0.09
Nodes (24): check(), launch(), reach(), Report, Port, Sites, SiteReport, urls() (+16 more)

### Community 12 - "invites.rs"
Cohesion: 0.09
Nodes (32): change_access(), check_network(), exchange(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER, Imported, invitation_accepts_combined_and_legacy_formats() (+24 more)

### Community 13 - "network.rs"
Cohesion: 0.10
Nodes (16): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+8 more)

### Community 14 - "Client"
Cohesion: 0.11
Nodes (7): Client, credentials_and_editable_logins_are_distinct(), only_admin_with_credentials_can_be_added(), migrates_bom_profile_and_reopens_multiple_profiles(), Profiles, read_json(), Access

### Community 15 - ".start"
Cohesion: 0.09
Nodes (13): AdapterCache, AdapterConfig, forward(), Network, Local, Service, Status, ConfiguringAdapter (+5 more)

### Community 16 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 17 - "motion_enabled"
Cohesion: 0.10
Nodes (17): changed(), field_feedback(), flag_invalid(), mark_done(), RowChange, showing_done(), Desktop, routing_fields() (+9 more)

### Community 18 - "tr"
Cohesion: 0.15
Nodes (13): Desktop, select_application(), select_file(), localized_notice(), tr(), footer_keeps_primary_on_the_right_and_wraps_without_overflow(), badge(), dialog_title() (+5 more)

### Community 19 - "app_tunnel.rs"
Cohesion: 0.12
Nodes (8): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), browsing_another_profile_keeps_the_last_quick_connection_target()

### Community 20 - "tunnel.rs"
Cohesion: 0.13
Nodes (11): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), system_program() (+3 more)

### Community 21 - ".subscription_table"
Cohesion: 0.15
Nodes (15): local(), Desktop, compact_name(), emoji_svg(), latency_color(), latency_label(), name_text(), name_tip() (+7 more)

### Community 22 - "ui/tests.rs"
Cohesion: 0.11
Nodes (23): background_install_merges_latest_profiles_and_keeps_selection(), check_routing_transition(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), connection_labels_clear_the_switch_in_both_languages(), crown_follows_saved_owner_across_protocols(), dashboard_and_editor_paint_the_figma_assets(), field_edges_contrast_with_fill_in_both_themes() (+15 more)

### Community 23 - "src/openflux.rs"
Cohesion: 0.12
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 24 - "client.rs"
Cohesion: 0.10
Nodes (14): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+6 more)

### Community 25 - "vpn_log.rs"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 26 - "ui/openflux.rs"
Cohesion: 0.15
Nodes (15): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, l(), linked() (+7 more)

### Community 27 - "socks_meter.rs"
Cohesion: 0.15
Nodes (4): Counts, loopback_counts_both_directions_and_releases_port(), Relay, Stream

### Community 28 - "services.rs"
Cohesion: 0.13
Nodes (15): Action, List, Remove, Restart, Start, Stop, Update, external_awg_commands_wait_for_confirmation() (+7 more)

### Community 29 - "SavedProfile"
Cohesion: 0.21
Nodes (18): lang(), local_peer(), make_profile(), Peer, register(), Reply, request(), rotate() (+10 more)

### Community 30 - ".show"
Cohesion: 0.10
Nodes (15): Action, Create, Rename, Revoke, Rotate, amnezia_link(), Dialog, Job (+7 more)

### Community 31 - "click"
Cohesion: 0.12
Nodes (19): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input() (+11 more)

### Community 32 - "vault.rs"
Cohesion: 0.16
Nodes (13): invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles, ServerMethods, ssh() (+5 more)

### Community 33 - ".show"
Cohesion: 0.20
Nodes (13): card(), switch_dialog(), lang(), section_title(), server_icon(), service_actions(), service_details(), first_frame_keeps_app_colors_when_windows_reports_the_opposite_theme() (+5 more)

### Community 34 - "ui.rs"
Cohesion: 0.12
Nodes (6): draw_crown(), HOVER_DURATION, paint_notice(), Toast, TOAST_LIFETIME, TOAST_MOTION

### Community 35 - "Ipv4Addr"
Cohesion: 0.22
Nodes (10): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_route(), ipv6_socket(), Routes (+2 more)

### Community 36 - "xray.rs"
Cohesion: 0.23
Nodes (19): Node, imports_links_and_lists(), validates_bundled_engine(), unpack(), unpack_feed(), auto_group_skips_dead_members_and_respects_stop(), configuration(), entry() (+11 more)

### Community 37 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 38 - "serve_connection"
Cohesion: 0.22
Nodes (6): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), STOP

### Community 39 - "awg.rs"
Cohesion: 0.17
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 40 - "mod.rs"
Cohesion: 0.12
Nodes (4): claim(), Command, ManagedChild, TunnelJob

### Community 42 - "awg_import.rs"
Cohesion: 0.15
Nodes (10): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED (+2 more)

### Community 43 - "menu.rs"
Cohesion: 0.18
Nodes (12): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+4 more)

### Community 44 - "testing.T"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 45 - ".show"
Cohesion: 0.17
Nodes (9): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, last_connection_uses_moscow_time_across_day_boundaries() (+1 more)

### Community 46 - "uplink_darwin.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 47 - "vless/tests.rs"
Cohesion: 0.22
Nodes (14): announcement(), feed(), prepare_with(), selected_link(), Child, encrypted_json_subscription_selects_a_group(), loopback_vless_data_transfer(), probe_requires_authenticated_vless_and_http_204() (+6 more)

### Community 48 - "zapret_darwin.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 49 - "tray.rs"
Cohesion: 0.14
Nodes (3): Action, Quit, Tray

### Community 50 - "main.go"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 52 - "vless.rs"
Cohesion: 0.22
Nodes (13): BAD, configuration(), download_as(), EMPTY, FETCH, parse(), prepare(), probe() (+5 more)

### Community 53 - "Listener"
Cohesion: 0.19
Nodes (5): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener

### Community 54 - "duration"
Cohesion: 0.17
Nodes (6): bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 55 - "AccessEntry"
Cohesion: 0.16
Nodes (12): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, AccessState (+4 more)

### Community 56 - "instant"
Cohesion: 0.15
Nodes (4): configure(), ENDPOINT, run_helper(), TOKEN

### Community 57 - ".update"
Cohesion: 0.19
Nodes (4): hide(), restore(), visible(), Desktop

### Community 58 - "Bridge"
Cohesion: 0.24
Nodes (4): Bridge, https(), initial_member(), Prepared

### Community 59 - "mac/credentials.rs"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 60 - "SetupProgress"
Cohesion: 0.23
Nodes (6): configure_server(), exchange_tracked(), setup_progress_keeps_the_final_response(), SetupProgress, update_and_list(), request()

### Community 61 - "InviteUi"
Cohesion: 0.22
Nodes (5): InviteUi, Operation, Import, Manage, Share

### Community 62 - "write"
Cohesion: 0.22
Nodes (7): Setup, domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 64 - "CommandExt"
Cohesion: 0.20
Nodes (7): FETCH, get(), MAX_BYTES, request(), subscription(), CommandExt, fetch()

### Community 65 - "Latency"
Cohesion: 0.26
Nodes (6): Key, Latency, ProbeEvent, Done, Started, probe()

### Community 66 - "ServiceRequest"
Cohesion: 0.20
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 67 - "popup"
Cohesion: 0.20
Nodes (8): GAP, HEIGHT, list(), popup(), PROFILE_HEIGHT, Rows, Profiles, Standard

### Community 68 - "io"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 69 - "tools-zapret.ps1"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 71 - "elevation.rs"
Cohesion: 0.24
Nodes (6): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW(), launch()

### Community 72 - "service_main"
Cohesion: 0.24
Nodes (9): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), report(), run(), service_main(), service_pid() (+1 more)

### Community 73 - "config.go"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 74 - "Signal"
Cohesion: 0.28
Nodes (6): Signal, Failed, Offline, Online, Pending, Unknown

### Community 75 - "site.js"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 76 - "Artwork"
Cohesion: 0.25
Nodes (3): Artwork, Assets, windows_allows_motion()

### Community 77 - ".draw"
Cohesion: 0.25
Nodes (7): copy_full_error_without_dismissing(), profile_controls_align_in_both_themes(), remove_last_dns_site_and_save_empty_cidr_list(), routing_info_click_pins_hint_without_changing_switch(), routing_tab_and_summary_fit_small_screens(), server_technology_clicks_use_selected_owner_without_connecting(), switch_waits_for_ready_and_reverses_without_motion()

### Community 78 - "server_access.rs"
Cohesion: 0.40
Nodes (5): GAP, HEADER, one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING, save_credentials()

### Community 79 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 80 - "UpdateJob"
Cohesion: 0.40
Nodes (3): UpdateJob, Check, Download

### Community 81 - "Install"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 85 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **98 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+93 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 536 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `SavedProfile` to `ru_ranges.rs`, `Mode`, `.profile_body`, `tools.rs`, `invites.rs`, `Client`, `tunnel.rs`, `.subscription_table`, `client.rs`, `ui/openflux.rs`, `services.rs`, `.show`, `vault.rs`, `.show`, `awg_import.rs`, `menu.rs`, `vless/tests.rs`, `vless.rs`, `SetupProgress`, `Desktop`, `Latency`, `server_access.rs`?**
  _High betweenness centrality (0.072) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 13 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _98 weakly-connected nodes found - possible missing edges._
- **Should `json` be split into smaller, more focused modules?**
  _Cohesion score 0.05112347969490827 - nodes in this community are weakly interconnected._
- **Why does `Client` connect `Client` to `home.rs`, `muted`, `.profile_body`, `tools.rs`, `tr`, `client.rs`, `ui/openflux.rs`, `services.rs`, `SavedProfile`, `.show`, `.show`, `ui.rs`, `.show`, `Desktop`, `Artwork`, `server_access.rs`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._
- **Are the 61 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 61 INFERRED edges - model-reasoned connections that need verification._
- **Should `ru_ranges.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06164383561643835 - nodes in this community are weakly interconnected._