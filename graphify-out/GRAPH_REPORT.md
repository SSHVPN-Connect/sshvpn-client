# Graph Report - sshvpnproject  (2026-12-21)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1781 nodes · 4572 edges · 90 communities (65 shown, 25 thin omitted)
- Extraction: 83% EXTRACTED · 17% INFERRED · 0% AMBIGUOUS · INFERRED: 762 edges (avg confidence: 0.81)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7f895cfb`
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
- uplinkBind
- ProfileTab
- build-diagnostics.ps1
- build-release.ps1

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 80 edges
2. `Client` - 59 edges
3. `tr()` - 55 edges
4. `muted()` - 45 edges
5. `Desktop` - 43 edges
6. `text_color()` - 35 edges
7. `SSHQuickMenu` - 29 edges
8. `rail()` - 28 edges
9. `Mode` - 27 edges
10. `selection_group()` - 26 edges

## Surprising Connections (you probably didn't know these)
- `server_management_requires_direct_root_login()` --calls--> `manages_server()`  [INFERRED]
  src/ui/tests.rs → src/ui.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/awg.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (90 total, 25 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (32): authorized(), main(), client_config(), fields(), install(), manage(), execute(), put() (+24 more)

### Community 1 - "vpn.rs"
Cohesion: 0.05
Nodes (34): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), SIDE (+26 more)

### Community 2 - "Client"
Cohesion: 0.08
Nodes (27): AwgPeer, Ipv4Prefix, Ipv4Routing, MAX_APPS, MAX_ROUTES, migrates_bom_profile_and_reopens_multiple_profiles(), read_json(), RouteSite (+19 more)

### Community 3 - "instance.rs"
Cohesion: 0.07
Nodes (36): decrypt(), encrypt(), transform(), is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW(), API (+28 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.07
Nodes (37): background_install_merges_latest_profiles_and_keeps_selection(), body_slide_tracks_selection_in_both_directions(), check_routing_transition(), closing_modal_fades_and_blocks_the_page_until_finished(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), copy_full_error_without_dismissing(), crown_follows_saved_owner_across_protocols() (+29 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.12
Nodes (33): reach(), Report, Port, SiteReport, urls(), best(), controls(), ControlSample (+25 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.05
Nodes (18): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, create_listener(), listener(), listener_acl(), MAX_REQUEST, named_pipe_transfers_config_and_cleanup_status() (+10 more)

### Community 8 - "invites.rs"
Cohesion: 0.14
Nodes (32): action_note(), action_row(), Cells, Cells<N>, compact_pill(), control(), danger_action(), danger_pill() (+24 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.07
Nodes (23): claim(), Command, CommandExt, ManagedChild, TunnelJob, download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement() (+15 more)

### Community 10 - "Channel"
Cohesion: 0.10
Nodes (32): Action, Create, Rename, Revoke, Rotate, amnezia_link(), Dialog, Job (+24 more)

### Community 11 - "profiles.rs"
Cohesion: 0.14
Nodes (20): Desktop, method_preview(), route_description(), route_summary(), subtitle_follows_the_main_strip_with_a_one_pass_late_update(), tr(), compact_name(), emoji_svg() (+12 more)

### Community 12 - "tray.rs"
Cohesion: 0.06
Nodes (9): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name(), INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline() (+1 more)

### Community 13 - "vpn_log.rs"
Cohesion: 0.11
Nodes (18): accent_fill(), Appearance, Artwork, Assets, border(), card(), draw_crown(), HOVER_DURATION (+10 more)

### Community 14 - "AccessEntry"
Cohesion: 0.11
Nodes (28): change_access(), check_network(), exchange(), generate(), HANDLER, invitation_accepts_combined_and_legacy_formats(), INVITATION_INSTALLER, INVITATIONS_MISSING (+20 more)

### Community 15 - "Profile"
Cohesion: 0.10
Nodes (16): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy(), add_unique() (+8 more)

### Community 16 - ".begin"
Cohesion: 0.09
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE

### Community 17 - "Tunnel"
Cohesion: 0.13
Nodes (21): same_server(), cache(), candidate(), connect(), eligible(), ipv6_and_unrelated_ssh_accounts(), Job, l() (+13 more)

### Community 18 - "updater.rs"
Cohesion: 0.14
Nodes (9): Desktop, select_application(), select_file(), muted(), footer_keeps_primary_on_the_right_and_wraps_without_overflow(), field(), field_label(), form_field() (+1 more)

### Community 19 - "askpass.rs"
Cohesion: 0.16
Nodes (18): auto_group_skips_dead_members_and_respects_stop(), Bridge, entry(), fields(), https(), imports_group_without_provider_side_effects(), initial_member(), member() (+10 more)

### Community 20 - "service_main"
Cohesion: 0.14
Nodes (10): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+2 more)

### Community 21 - "redeem"
Cohesion: 0.13
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 22 - "ServiceRequest"
Cohesion: 0.11
Nodes (14): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+6 more)

### Community 23 - "Picker"
Cohesion: 0.13
Nodes (15): rotation_replay_preserves_profile_and_same_named_peer(), Profiles, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles (+7 more)

### Community 24 - "exchange"
Cohesion: 0.14
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 26 - "Tray"
Cohesion: 0.13
Nodes (13): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+5 more)

### Community 27 - "AccessChange"
Cohesion: 0.12
Nodes (14): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, Completion (+6 more)

### Community 28 - "AccessState"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 29 - "authorized_session"
Cohesion: 0.15
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 30 - "install-invitations.sh"
Cohesion: 0.19
Nodes (18): get(), fetch(), system_program(), BAD, configuration(), download_as(), EMPTY, FETCH (+10 more)

### Community 31 - "install-server.sh"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 32 - "stop-client.ps1"
Cohesion: 0.14
Nodes (5): check(), launch(), Sites, closing_job_terminates_both_tunnel_processes(), TunnelJob

### Community 33 - "build-release.ps1"
Cohesion: 0.15
Nodes (12): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+4 more)

### Community 34 - "network-service.ps1"
Cohesion: 0.12
Nodes (5): Action, Quit, hide(), restore(), Tray

### Community 36 - "Profiles"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 37 - "Vpn"
Cohesion: 0.11
Nodes (17): Mode, Awg, Socks5, SystemVpn, Vless, addresses_stay_hidden_until_details_clicked(), Subtitle, SubtitleSlide (+9 more)

### Community 38 - "Ipv4Prefix"
Cohesion: 0.28
Nodes (6): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), service_main()

### Community 39 - "serve_connection"
Cohesion: 0.20
Nodes (7): AdapterCache, AdapterConfig, forward(), Network, Local, Service, WindowsTunnel

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.13
Nodes (5): configure(), ENDPOINT, TOKEN, FETCH, MAX_BYTES

### Community 41 - "config.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 42 - "elevation.rs"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 43 - "exchange"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 44 - "system_program"
Cohesion: 0.29
Nodes (6): attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile

### Community 45 - "rkn-progress.py"
Cohesion: 0.18
Nodes (3): CpuTimes, Log, Trace

### Community 46 - "site.js"
Cohesion: 0.15
Nodes (3): FILE_LOCK, NEXT_SESSION, SAMPLE_INTERVAL

### Community 47 - "change_access"
Cohesion: 0.21
Nodes (9): profile_subtitle(), hover_color(), only_direct_selection_moves_highlight(), segments(), selection_group(), selection_progress(), SELECTION_SECONDS, SelectionMotion (+1 more)

### Community 48 - "Log"
Cohesion: 0.16
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 50 - "serve_apps"
Cohesion: 0.19
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 51 - "AccessState"
Cohesion: 0.21
Nodes (9): Key, Latency, Measurement, Https, Tcp, probe_id(), ProbeEvent, Done (+1 more)

### Community 52 - "read_packets"
Cohesion: 0.26
Nodes (12): selected_link(), Child, encrypted_json_subscription_selects_a_group(), imports_links_and_lists(), loopback_vless_data_transfer(), probe_requires_authenticated_vless_and_http_204(), progress_tracks_each_probe_separately(), refresh_retains_server_and_protects_secrets() (+4 more)

### Community 53 - "uplinkBind"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 54 - "Ipv4Routing"
Cohesion: 0.24
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 55 - "install-invitations.sh"
Cohesion: 0.18
Nodes (10): Access, last_successful_access_list_is_cached_per_server(), AccessEntry, AccessState, Active, Expired, Pending, Revoked (+2 more)

### Community 56 - "install-server.sh"
Cohesion: 0.22
Nodes (5): InviteUi, Operation, Import, Manage, Share

### Community 57 - "stop-client.ps1"
Cohesion: 0.23
Nodes (7): configure_server(), exchange_tracked(), first_setup_installs_missing_components_and_manual_update_checks_versions(), setup_installer(), setup_progress_keeps_the_final_response(), setup_server(), SetupProgress

### Community 58 - "launch-scripts/postinstall"
Cohesion: 0.20
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 60 - "package.sh"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 62 - "build-diagnostics.ps1"
Cohesion: 0.36
Nodes (6): distant_methods_pass_through_each_slot_and_clip_inside_panel(), outgoing_screen_moves_without_live_controls_or_overlapping_content(), dialog_frame(), input_frame(), rounded(), surface()

### Community 63 - "build-release.ps1"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 64 - "install-invitations.sh"
Cohesion: 0.25
Nodes (7): Signal, Failed, Offline, Online, Pending, Unknown, status_light()

### Community 65 - "stop-client.ps1"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 68 - "network-service.ps1"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 69 - "ssh-tunnel"
Cohesion: 0.40
Nodes (3): UpdateJob, Check, Download

### Community 70 - "ProfileTab"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 75 - "launch-scripts/postinstall"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **83 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+78 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 485 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `Channel` to `vpn.rs`, `Client`, `invites.rs`, `profiles.rs`, `AccessEntry`, `Tunnel`, `updater.rs`, `service_main`, `ServiceRequest`, `Picker`, `open_invitation`, `AccessChange`, `install-invitations.sh`, `stop-client.ps1`, `build-release.ps1`, `Vpn`, `create_listener`, `AccessState`, `read_packets`, `install-invitations.sh`, `stop-client.ps1`, `sign-update.sh`, `scripts/postinstall`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Are the 14 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 14 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _83 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.050917336631622345 - nodes in this community are weakly interconnected._
- **Why does `Client` connect `open_invitation` to `stop-client.ps1`, `vpn.rs`, `app_tunnel.rs`, `Channel`, `vpn_log.rs`, `create_listener`, `updater.rs`, `Tunnel`, `ServiceRequest`, `Picker`, `AccessChange`, `sign-update.sh`, `build-diagnostics.ps1`?**
  _High betweenness centrality (0.040) - this node is a cross-community bridge._
- **Are the 22 inferred relationships involving `Client` (e.g. with `.poll()` and `.show()`) actually correct?**
  _`Client` has 22 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05021173623714459 - nodes in this community are weakly interconnected._