# Graph Report - sshvpnproject  (2026-12-23)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2022 nodes · 5320 edges · 102 communities (82 shown, 20 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 955 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d58be36c`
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
- sign-update.sh
- sign-update.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 79 edges
2. `Client` - 65 edges
3. `muted()` - 62 edges
4. `tr()` - 58 edges
5. `text_color()` - 49 edges
6. `Desktop` - 46 edges
7. `rail()` - 36 edges
8. `Mode` - 32 edges
9. `layout_fixture()` - 30 edges
10. `accent()` - 30 edges

## Surprising Connections (you probably didn't know these)
- `switch_dialog_requires_explicit_confirmation()` --calls--> `switch_dialog()`  [INFERRED]
  src/ui/home/tests.rs → src/ui/home.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `sidebar_reverses_without_jumping()` --calls--> `sidebar_body()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`
- 2-file cycle: `src/awg.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (102 total, 20 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (32): authorized(), main(), client_config(), fields(), install(), manage(), execute(), put() (+24 more)

### Community 1 - "vpn.rs"
Cohesion: 0.05
Nodes (41): GAP, HEIGHT, item(), list(), list_picker(), popup(), PROFILE_HEIGHT, Rows (+33 more)

### Community 2 - "Client"
Cohesion: 0.06
Nodes (41): Ipv4Prefix, Ipv4Routing, MAX_ROUTES, RouteSite, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), apply(), Batch, Catalog (+33 more)

### Community 3 - "instance.rs"
Cohesion: 0.05
Nodes (17): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), INVITED_VPN_COMMAND, MTU, multi_vpn_rejects_addresses_outside_session_slots() (+9 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.13
Nodes (29): addresses_stay_hidden_until_details_clicked(), progress(), report_table(), accent(), accent_fill(), border(), card(), error_color() (+21 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.09
Nodes (34): Action, Create, Rename, Revoke, Rotate, amnezia_link(), Dialog, icon() (+26 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.11
Nodes (21): Desktop, profile_subtitle(), route_description(), route_summary(), subtitle_follows_the_main_strip_with_a_one_pass_late_update(), tr(), compact_name(), latency_label() (+13 more)

### Community 8 - "invites.rs"
Cohesion: 0.07
Nodes (11): Appearance, Assets, Desktop, draw_crown(), HOVER_DURATION, localized_notice(), Toast, TOAST_LIFETIME (+3 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.14
Nodes (34): action_note(), activity(), activity_icon(), animated_flag(), busy_action(), Cells, control(), danger_action() (+26 more)

### Community 10 - "Channel"
Cohesion: 0.13
Nodes (20): method_preview(), switch_dialog(), muted(), Desktop, routing_fields(), ru_exclusion_control(), section_title(), server_icon() (+12 more)

### Community 11 - "profiles.rs"
Cohesion: 0.08
Nodes (27): zapret_check_keeps_strategy_section_in_place(), Access, GAP, HEADER, lang(), one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING, save_credentials() (+19 more)

### Community 12 - "tray.rs"
Cohesion: 0.06
Nodes (16): app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, create_listener(), listener(), listener_acl(), MAX_REQUEST, named_pipe_transfers_config_and_cleanup_status(), PIPE (+8 more)

### Community 13 - "vpn_log.rs"
Cohesion: 0.09
Nodes (15): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+7 more)

### Community 14 - "AccessEntry"
Cohesion: 0.11
Nodes (19): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+11 more)

### Community 15 - "Profile"
Cohesion: 0.11
Nodes (10): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+2 more)

### Community 16 - ".begin"
Cohesion: 0.10
Nodes (27): first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER, Imported, invitation_accepts_combined_and_legacy_formats(), INVITATION_INSTALLER, INVITATIONS_MISSING, INVITATIONS_REQUIRED (+19 more)

### Community 17 - "Tunnel"
Cohesion: 0.09
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE

### Community 18 - "updater.rs"
Cohesion: 0.15
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 19 - "askpass.rs"
Cohesion: 0.10
Nodes (12): AdapterCache, forward(), Network, Local, Service, Status, ConfiguringAdapter, Ready (+4 more)

### Community 20 - "service_main"
Cohesion: 0.08
Nodes (7): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace, Traffic

### Community 21 - "redeem"
Cohesion: 0.16
Nodes (15): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterConfig, add_address(), available_name(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface() (+7 more)

### Community 23 - "Picker"
Cohesion: 0.13
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 24 - "exchange"
Cohesion: 0.15
Nodes (18): urls(), best(), controls(), ControlSample, diagnostic_sites(), lang(), load(), outcome() (+10 more)

### Community 25 - "open_invitation"
Cohesion: 0.15
Nodes (16): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, l(), linked() (+8 more)

### Community 26 - "Tray"
Cohesion: 0.11
Nodes (21): background_install_merges_latest_profiles_and_keeps_selection(), check_routing_transition(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), connection_labels_clear_the_switch_in_both_languages(), dashboard_and_editor_paint_the_figma_assets(), field_edges_contrast_with_fill_in_both_themes(), intermediate_slides_ignore_clicks_without_dimming() (+13 more)

### Community 27 - "AccessChange"
Cohesion: 0.13
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 28 - "AccessState"
Cohesion: 0.10
Nodes (13): ActiveProfile, main(), set_taskbar_identity(), set_window_icons(), Authentication, Key, Password, Mode (+5 more)

### Community 29 - "authorized_session"
Cohesion: 0.14
Nodes (4): Counts, loopback_counts_both_directions_and_releases_port(), Relay, Stream

### Community 30 - "install-invitations.sh"
Cohesion: 0.16
Nodes (13): invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles, ServerMethods, ssh() (+5 more)

### Community 31 - "install-server.sh"
Cohesion: 0.18
Nodes (8): Desktop, select_application(), select_file(), field(), field_label(), form_field(), input_frame(), text_input()

### Community 32 - "stop-client.ps1"
Cohesion: 0.21
Nodes (7): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), service_main(), STOP

### Community 33 - "build-release.ps1"
Cohesion: 0.18
Nodes (19): get(), fetch(), BAD, configuration(), download_as(), EMPTY, FETCH, parse() (+11 more)

### Community 34 - "network-service.ps1"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 35 - "ssh-tunnel"
Cohesion: 0.16
Nodes (10): changed(), field_feedback(), flag_invalid(), mark_done(), RowChange, showing_done(), animated_modal(), enter_progress() (+2 more)

### Community 36 - "Profiles"
Cohesion: 0.15
Nodes (13): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+5 more)

### Community 38 - "Ipv4Prefix"
Cohesion: 0.26
Nodes (17): Node, auto_group_skips_dead_members_and_respects_stop(), configuration(), entry(), fields(), imports_group_without_provider_side_effects(), json_entries(), member() (+9 more)

### Community 39 - "serve_connection"
Cohesion: 0.16
Nodes (13): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input(), idle_return_waits_for_edits_and_restarts_after_closing() (+5 more)

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 41 - "config.go"
Cohesion: 0.17
Nodes (9): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+1 more)

### Community 42 - "elevation.rs"
Cohesion: 0.13
Nodes (7): Connection, Apps, Awg, OpenFlux, Socks, Vpn, claim()

### Community 43 - "exchange"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 44 - "system_program"
Cohesion: 0.13
Nodes (12): Artwork, external_awg_commands_wait_for_confirmation(), body_slide_tracks_selection_in_both_directions(), closing_modal_fades_and_blocks_the_page_until_finished(), copy_full_error_without_dismissing(), notices_do_not_shift_or_block_profile_controls(), profile_controls_align_in_both_themes(), remove_last_dns_site_and_save_empty_cidr_list() (+4 more)

### Community 45 - "rkn-progress.py"
Cohesion: 0.20
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 46 - "site.js"
Cohesion: 0.18
Nodes (9): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, last_connection_uses_moscow_time_across_day_boundaries() (+1 more)

### Community 47 - "change_access"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 48 - "Log"
Cohesion: 0.19
Nodes (9): check_network(), configure_server(), exchange(), exchange_tracked(), request(), setup_progress_keeps_the_final_response(), setup_server(), SetupProgress (+1 more)

### Community 49 - "create_listener"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 50 - "serve_apps"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 51 - "AccessState"
Cohesion: 0.14
Nodes (8): AwgPeer, MAX_APPS, migrates_bom_profile_and_reopens_multiple_profiles(), PreferredMethod, LinkedSsh, Native, OpenFlux, read_json()

### Community 52 - "read_packets"
Cohesion: 0.15
Nodes (3): hide(), restore(), visible()

### Community 53 - "uplinkBind"
Cohesion: 0.25
Nodes (7): adapter_sample(), format_rate(), Meter, paint(), Rates, Sample, speed_units()

### Community 54 - "Ipv4Routing"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 55 - "install-invitations.sh"
Cohesion: 0.21
Nodes (8): check(), launch(), reach(), Report, Port, Sites, SiteReport, single_port()

### Community 56 - "install-server.sh"
Cohesion: 0.24
Nodes (4): Bridge, https(), initial_member(), Prepared

### Community 57 - "stop-client.ps1"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 58 - "launch-scripts/postinstall"
Cohesion: 0.22
Nodes (3): closing_job_terminates_both_tunnel_processes(), TunnelJob, system_program()

### Community 59 - "scripts/postinstall"
Cohesion: 0.22
Nodes (5): InviteUi, Operation, Import, Manage, Share

### Community 60 - "package.sh"
Cohesion: 0.23
Nodes (8): Key, Latency, Measurement, Https, Tcp, ProbeEvent, Done, Started

### Community 61 - "sign-update.sh"
Cohesion: 0.27
Nodes (7): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy()

### Community 62 - "build-diagnostics.ps1"
Cohesion: 0.20
Nodes (3): Command, ManagedChild, TunnelJob

### Community 63 - "build-release.ps1"
Cohesion: 0.20
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 64 - "install-invitations.sh"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 66 - "launch-scripts/postinstall"
Cohesion: 0.24
Nodes (8): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, list()

### Community 67 - "scripts/postinstall"
Cohesion: 0.29
Nodes (6): only_direct_selection_moves_highlight(), segments(), selection_group(), selection_progress(), SELECTION_SECONDS, SelectionMotion

### Community 68 - "network-service.ps1"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 69 - "ssh-tunnel"
Cohesion: 0.22
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 70 - "ProfileTab"
Cohesion: 0.22
Nodes (8): host_tabs_keep_ssh_login_but_import_never_receives_password(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless, Invite, Ssh

### Community 71 - "adapter_label"
Cohesion: 0.22
Nodes (5): IdleReturn, INTERVALS, PAGE, SCENES, settings_gallery_applies_and_restores_appearance()

### Community 72 - "install-invitations.sh"
Cohesion: 0.36
Nodes (6): Child, loopback_vless_data_transfer(), probe_requires_authenticated_vless_and_http_204(), progress_tracks_each_probe_separately(), URI, windows_xhttp_bridge_roundtrip()

### Community 73 - "install-server.sh"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 74 - "stop-client.ps1"
Cohesion: 0.28
Nodes (4): is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW()

### Community 75 - "launch-scripts/postinstall"
Cohesion: 0.28
Nodes (6): Signal, Failed, Offline, Online, Pending, Unknown

### Community 76 - "scripts/postinstall"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 77 - "package.sh"
Cohesion: 0.25
Nodes (3): FETCH, MAX_BYTES, CommandExt

### Community 78 - "sign-update.sh"
Cohesion: 0.29
Nodes (3): Action, Quit, Tray

### Community 79 - "build-diagnostics.ps1"
Cohesion: 0.32
Nodes (7): Subtitle, SubtitleSlide, Technology, Awg, OpenFlux, Ssh, Vless

### Community 81 - "uplinkBind"
Cohesion: 0.33
Nodes (6): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, change_access()

### Community 82 - "ProfileTab"
Cohesion: 0.40
Nodes (3): crown_follows_saved_owner_across_protocols(), frame_has_crown(), managed_awg_uses_vault_for_all_methods_without_creating_ssh_profiles()

### Community 83 - "launch-scripts/postinstall"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 84 - "scripts/postinstall"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 87 - "network-service.ps1"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **98 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+93 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 541 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `invites.rs` to `vpn.rs`, `Client`, `vpn_service.rs`, `app_tunnel.rs`, `invite_ui.rs`, `Channel`, `profiles.rs`, `Tunnel`, `ServiceRequest`, `exchange`, `open_invitation`, `Tray`, `Profiles`, `serve_connection`, `Log`, `scripts/postinstall`, `package.sh`, `sign-update.sh`, `build-diagnostics.ps1`, `build-release.ps1`, `network-service.ps1`?**
  _High betweenness centrality (0.052) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 13 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _98 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05112347969490827 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `app_tunnel.rs` to `Client`, `invites.rs`, `Channel`, `profiles.rs`, `AccessEntry`, `Profile`, `.begin`, `ServiceRequest`, `open_invitation`, `AccessState`, `install-invitations.sh`, `install-server.sh`, `build-release.ps1`, `Profiles`, `elevation.rs`, `Log`, `AccessState`, `install-invitations.sh`, `package.sh`, `stop-client.ps1`, `launch-scripts/postinstall`, `build-release.ps1`, `uplinkBind`?**
  _High betweenness centrality (0.051) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `Client` (e.g. with `.poll()` and `.show()`) actually correct?**
  _`Client` has 24 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05092276144907724 - nodes in this community are weakly interconnected._