# Graph Report - sshvpnproject  (2026-12-22)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1941 nodes · 5100 edges · 99 communities (78 shown, 21 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 929 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `140f36ca`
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
- sshvpn.local/net
- Profiles
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 79 edges
2. `Client` - 62 edges
3. `muted()` - 58 edges
4. `tr()` - 58 edges
5. `text_color()` - 47 edges
6. `Desktop` - 45 edges
7. `rail()` - 39 edges
8. `layout_fixture()` - 36 edges
9. `Mode` - 32 edges
10. `mix()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `sidebar_reverses_without_jumping()` --calls--> `sidebar_body()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs
- `switch_dialog_requires_explicit_confirmation()` --calls--> `switch_dialog()`  [INFERRED]
  src/ui/home/tests.rs → src/ui/home.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`
- 2-file cycle: `src/awg.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (99 total, 21 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (32): authorized(), main(), client_config(), fields(), install(), manage(), execute(), put() (+24 more)

### Community 1 - "vpn.rs"
Cohesion: 0.06
Nodes (55): BAD, configuration(), download_as(), EMPTY, FETCH, Key, Latency, Measurement (+47 more)

### Community 2 - "Client"
Cohesion: 0.10
Nodes (29): list_picker(), accent(), accent_fill(), border(), card(), route_summary(), landscape(), power() (+21 more)

### Community 3 - "instance.rs"
Cohesion: 0.06
Nodes (45): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy(), add_unique() (+37 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.09
Nodes (47): action_note(), activity(), activity_icon(), animated_flag(), busy_action(), Cells, control(), danger_action() (+39 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.07
Nodes (32): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+24 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.05
Nodes (8): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout(), read_packets(), vpn_stream_starts_with_a_packet_greeting()

### Community 8 - "invites.rs"
Cohesion: 0.12
Nodes (17): Desktop, method_preview(), route_description(), Desktop, routing_fields(), only_direct_selection_moves_highlight(), segments(), selection_group() (+9 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.09
Nodes (30): change_access(), check_network(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER, Imported, invitation_accepts_combined_and_legacy_formats(), INVITATION_INSTALLER (+22 more)

### Community 10 - "Channel"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 11 - "profiles.rs"
Cohesion: 0.09
Nodes (16): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+8 more)

### Community 12 - "tray.rs"
Cohesion: 0.09
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE

### Community 13 - "vpn_log.rs"
Cohesion: 0.14
Nodes (11): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+3 more)

### Community 14 - "AccessEntry"
Cohesion: 0.11
Nodes (19): check(), launch(), reach(), Report, Port, Sites, urls(), best() (+11 more)

### Community 15 - "Profile"
Cohesion: 0.11
Nodes (21): background_install_merges_latest_profiles_and_keeps_selection(), check_routing_transition(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), connection_labels_clear_the_switch_in_both_languages(), crown_follows_saved_owner_across_protocols(), dashboard_and_editor_paint_the_figma_assets(), field_edges_contrast_with_fill_in_both_themes() (+13 more)

### Community 17 - "Tunnel"
Cohesion: 0.08
Nodes (9): FETCH, get(), MAX_BYTES, claim(), Command, CommandExt, ManagedChild, TunnelJob (+1 more)

### Community 18 - "updater.rs"
Cohesion: 0.12
Nodes (17): addresses_stay_hidden_until_details_clicked(), Access, lang(), one_server_keeps_owner_separate_from_device_and_other_logins(), save_credentials(), Action, List, Remove (+9 more)

### Community 19 - "askpass.rs"
Cohesion: 0.15
Nodes (16): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, l(), linked() (+8 more)

### Community 20 - "service_main"
Cohesion: 0.14
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 21 - "redeem"
Cohesion: 0.19
Nodes (22): lang(), local_peer(), make_profile(), Peer, qr_bitmap(), qr_frames(), qr_version(), register() (+14 more)

### Community 22 - "ServiceRequest"
Cohesion: 0.14
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 23 - "Picker"
Cohesion: 0.18
Nodes (8): Desktop, select_application(), select_file(), localized_notice(), tr(), badge(), field(), field_label()

### Community 24 - "exchange"
Cohesion: 0.13
Nodes (13): changed(), field_feedback(), flag_invalid(), mark_done(), RowChange, showing_done(), closing_modal_fades_and_blocks_the_page_until_finished(), transition_eases_to_rest_and_respects_disabled_motion() (+5 more)

### Community 25 - "open_invitation"
Cohesion: 0.16
Nodes (18): download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable(), load_with() (+10 more)

### Community 26 - "Tray"
Cohesion: 0.17
Nodes (12): SiteReport, lang(), outcome(), progress(), render_both_screens(), report_table(), Setup, strategy_table() (+4 more)

### Community 27 - "AccessChange"
Cohesion: 0.14
Nodes (13): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+5 more)

### Community 28 - "AccessState"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 29 - "authorized_session"
Cohesion: 0.16
Nodes (13): invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles, ServerMethods, ssh() (+5 more)

### Community 30 - "install-invitations.sh"
Cohesion: 0.17
Nodes (11): switch_dialog(), english_share_and_bypass_render_in_english(), footer_keeps_primary_on_the_right_and_wraps_without_overflow(), outgoing_screen_moves_without_live_controls_or_overlapping_content(), action_row(), compact_pill(), dialog_frame(), dialog_title() (+3 more)

### Community 31 - "install-server.sh"
Cohesion: 0.25
Nodes (17): RouteSite, apply(), Batch, Catalog, catalog(), dns_site(), domain(), from_iplist() (+9 more)

### Community 32 - "stop-client.ps1"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 33 - "build-release.ps1"
Cohesion: 0.12
Nodes (6): Action, Quit, hide(), restore(), Tray, visible()

### Community 34 - "network-service.ps1"
Cohesion: 0.11
Nodes (11): Action, Create, Rename, Revoke, Rotate, amnezia_link(), Dialog, icon() (+3 more)

### Community 35 - "ssh-tunnel"
Cohesion: 0.16
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 36 - "Profiles"
Cohesion: 0.15
Nodes (12): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+4 more)

### Community 37 - "Vpn"
Cohesion: 0.13
Nodes (7): AwgPeer, Ipv4Prefix, MAX_APPS, MAX_ROUTES, migrates_bom_profile_and_reopens_multiple_profiles(), read_json(), split_routes_normalize_prefixes_and_reject_invalid_cidrs()

### Community 38 - "Ipv4Prefix"
Cohesion: 0.15
Nodes (10): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterCache, AdapterConfig, available_name(), forward(), Network, Local (+2 more)

### Community 39 - "serve_connection"
Cohesion: 0.14
Nodes (5): configure(), ENDPOINT, TOKEN, closing_job_terminates_both_tunnel_processes(), TunnelJob

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.14
Nodes (14): AccessEntry, AccessState, Active, Expired, Pending, Revoked, configure_server(), exchange() (+6 more)

### Community 42 - "elevation.rs"
Cohesion: 0.23
Nodes (6): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), STOP

### Community 43 - "exchange"
Cohesion: 0.11
Nodes (15): PowerState, Busy, Empty, Offline, Online, Demo, Connecting, Disconnecting (+7 more)

### Community 44 - "system_program"
Cohesion: 0.19
Nodes (5): Desktop, UpdateJob, Check, Download, Desktop

### Community 45 - "rkn-progress.py"
Cohesion: 0.15
Nodes (9): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED (+1 more)

### Community 46 - "site.js"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 47 - "change_access"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 48 - "Log"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 49 - "create_listener"
Cohesion: 0.18
Nodes (9): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, last_connection_uses_moscow_time_across_day_boundaries() (+1 more)

### Community 50 - "serve_apps"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 51 - "AccessState"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 52 - "read_packets"
Cohesion: 0.16
Nodes (12): draw_crown(), body_slide_tracks_selection_in_both_directions(), copy_full_error_without_dismissing(), distant_methods_pass_through_each_slot_and_clip_inside_panel(), intermediate_slides_ignore_clicks_without_dimming(), profile_controls_align_in_both_themes(), remove_last_dns_site_and_save_empty_cidr_list(), routing_info_click_pins_hint_without_changing_switch() (+4 more)

### Community 53 - "uplinkBind"
Cohesion: 0.18
Nodes (3): CpuTimes, Log, Trace

### Community 54 - "Ipv4Routing"
Cohesion: 0.15
Nodes (3): FILE_LOCK, NEXT_SESSION, SAMPLE_INTERVAL

### Community 55 - "install-invitations.sh"
Cohesion: 0.17
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 56 - "install-server.sh"
Cohesion: 0.18
Nodes (12): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), protocol_choice_survives_reload_per_server(), protocol_menu_applies_ssh_mode_without_connecting(), quick_choice_selects_without_connecting() (+4 more)

### Community 57 - "stop-client.ps1"
Cohesion: 0.16
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 58 - "launch-scripts/postinstall"
Cohesion: 0.21
Nodes (8): compact_name(), emoji_svg(), latency_label(), name_text(), name_tip(), short_name(), renders_flag_and_infinity_as_images(), Cells<N>

### Community 59 - "scripts/postinstall"
Cohesion: 0.32
Nodes (4): Desktop, local(), Method, Desktop

### Community 60 - "package.sh"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 61 - "sign-update.sh"
Cohesion: 0.15
Nodes (4): Picker, PAGE, SCENES, settings_gallery_applies_and_restores_appearance()

### Community 63 - "build-release.ps1"
Cohesion: 0.20
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 64 - "install-invitations.sh"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 65 - "stop-client.ps1"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 66 - "launch-scripts/postinstall"
Cohesion: 0.24
Nodes (3): Ipv4Routing, lang(), Picker

### Community 67 - "scripts/postinstall"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 68 - "network-service.ps1"
Cohesion: 0.25
Nodes (4): authorized_session(), console_process(), report(), service_main()

### Community 69 - "ssh-tunnel"
Cohesion: 0.28
Nodes (4): is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW()

### Community 70 - "ProfileTab"
Cohesion: 0.25
Nodes (6): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server()

### Community 71 - "adapter_label"
Cohesion: 0.22
Nodes (8): host_tabs_keep_ssh_login_but_import_never_receives_password(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless, Invite, Ssh

### Community 72 - "install-invitations.sh"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 74 - "stop-client.ps1"
Cohesion: 0.25
Nodes (3): Artwork, Assets, windows_allows_motion()

### Community 75 - "launch-scripts/postinstall"
Cohesion: 0.29
Nodes (4): Authentication, Key, Password, Login

### Community 78 - "sign-update.sh"
Cohesion: 0.33
Nodes (7): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), run(), service_pid(), wide()

### Community 79 - "build-diagnostics.ps1"
Cohesion: 0.53
Nodes (5): Route, Empty, Flux, Native, Ssh

### Community 80 - "build-release.ps1"
Cohesion: 0.40
Nodes (4): Operation, Import, Manage, Share

### Community 81 - "uplinkBind"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 82 - "ProfileTab"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 84 - "scripts/postinstall"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **95 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+90 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 525 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `system_program` to `vpn.rs`, `Client`, `ru_ranges.rs`, `invites.rs`, `profiles.rs`, `tray.rs`, `Profile`, `.begin`, `updater.rs`, `askpass.rs`, `redeem`, `open_invitation`, `Tray`, `build-release.ps1`, `network-service.ps1`, `Profiles`, `tools-zapret.ps1`, `exchange`, `install-server.sh`, `launch-scripts/postinstall`, `install-server.sh`, `stop-client.ps1`, `scripts/postinstall`, `package.sh`, `scripts/postinstall`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 13 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _95 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.050917336631622345 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `redeem` to `vpn.rs`, `ru_ranges.rs`, `invites.rs`, `tunnel.rs`, `profiles.rs`, `vpn_log.rs`, `AccessEntry`, `.begin`, `updater.rs`, `askpass.rs`, `Picker`, `authorized_session`, `install-invitations.sh`, `network-service.ps1`, `Profiles`, `Vpn`, `tools-zapret.ps1`, `system_program`, `rkn-progress.py`, `launch-scripts/postinstall`, `launch-scripts/postinstall`, `package.sh`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._
- **Are the 22 inferred relationships involving `Client` (e.g. with `.poll()` and `.show()`) actually correct?**
  _`Client` has 22 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06004543979227524 - nodes in this community are weakly interconnected._