# Graph Report - sshvpnproject  (2026-12-22)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1895 nodes · 5049 edges · 106 communities (80 shown, 26 thin omitted)
- Extraction: 82% EXTRACTED · 18% INFERRED · 0% AMBIGUOUS · INFERRED: 930 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0a3badc6`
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
- ssh-tunnel
- sshvpn.local/net
- Profiles
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 81 edges
2. `Client` - 60 edges
3. `muted()` - 58 edges
4. `tr()` - 58 edges
5. `text_color()` - 46 edges
6. `Desktop` - 44 edges
7. `rail()` - 38 edges
8. `mix()` - 32 edges
9. `accent()` - 31 edges
10. `Mode` - 30 edges

## Surprising Connections (you probably didn't know these)
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs
- `server_management_requires_direct_root_login()` --calls--> `manages_server()`  [INFERRED]
  src/ui/tests.rs → src/ui.rs
- `transition_eases_to_rest_and_respects_disabled_motion()` --calls--> `enter_progress()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs

## Import Cycles
- 2-file cycle: `src/awg.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (106 total, 26 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (32): authorized(), main(), client_config(), fields(), install(), manage(), execute(), put() (+24 more)

### Community 1 - "vpn.rs"
Cohesion: 0.07
Nodes (38): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+30 more)

### Community 2 - "Client"
Cohesion: 0.10
Nodes (40): action_note(), activity(), activity_icon(), animated_flag(), animated_modal(), busy_action(), Cells, compact_pill() (+32 more)

### Community 3 - "instance.rs"
Cohesion: 0.06
Nodes (28): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, Completion (+20 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.09
Nodes (32): Action, Create, Rename, Revoke, Rotate, amnezia_link(), Dialog, Job (+24 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.08
Nodes (36): background_install_merges_latest_profiles_and_keeps_selection(), body_slide_tracks_selection_in_both_directions(), check_routing_transition(), closing_modal_fades_and_blocks_the_page_until_finished(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), connection_labels_clear_the_switch_in_both_languages(), copy_full_error_without_dismissing() (+28 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.05
Nodes (13): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), authorized_session(), CLIENT_ACCESS, console_process(), MAX_REQUEST, PIPE, PIPE_BUFFER (+5 more)

### Community 8 - "invites.rs"
Cohesion: 0.05
Nodes (8): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout(), read_packets(), vpn_stream_starts_with_a_packet_greeting()

### Community 9 - "tunnel.rs"
Cohesion: 0.09
Nodes (34): AccessEntry, change_access(), check_network(), configure_server(), exchange(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER (+26 more)

### Community 10 - "Channel"
Cohesion: 0.18
Nodes (24): accent(), accent_fill(), border(), card(), route_summary(), landscape(), power(), scenery() (+16 more)

### Community 11 - "profiles.rs"
Cohesion: 0.10
Nodes (15): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+7 more)

### Community 12 - "tray.rs"
Cohesion: 0.15
Nodes (16): Desktop, method_preview(), route_description(), localized_notice(), tr(), latency_label(), only_direct_selection_moves_highlight(), segments() (+8 more)

### Community 13 - "vpn_log.rs"
Cohesion: 0.13
Nodes (21): same_server(), manages_server(), cache(), candidate(), connect(), eligible(), ipv6_and_unrelated_ssh_accounts(), Job (+13 more)

### Community 14 - "AccessEntry"
Cohesion: 0.14
Nodes (12): exchange_tracked(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy() (+4 more)

### Community 15 - "Profile"
Cohesion: 0.11
Nodes (18): addresses_stay_hidden_until_details_clicked(), Access, lang(), login_index(), one_server_keeps_owner_separate_from_device_and_other_logins(), save_credentials(), Action, List (+10 more)

### Community 16 - ".begin"
Cohesion: 0.14
Nodes (18): urls(), best(), controls(), ControlSample, diagnostic_sites(), lang(), load(), outcome() (+10 more)

### Community 17 - "Tunnel"
Cohesion: 0.10
Nodes (16): changed(), field_feedback(), flag_invalid(), mark_done(), RowChange, showing_done(), distant_methods_pass_through_each_slot_and_clip_inside_panel(), english_share_and_bypass_render_in_english() (+8 more)

### Community 18 - "updater.rs"
Cohesion: 0.11
Nodes (14): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+6 more)

### Community 19 - "askpass.rs"
Cohesion: 0.14
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 20 - "service_main"
Cohesion: 0.14
Nodes (15): Profiles, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles, ServerMethods (+7 more)

### Community 21 - "redeem"
Cohesion: 0.14
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 22 - "ServiceRequest"
Cohesion: 0.21
Nodes (18): Ipv4Routing, RouteSite, apply(), Batch, Catalog, catalog(), dns_site(), domain() (+10 more)

### Community 24 - "exchange"
Cohesion: 0.20
Nodes (11): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+3 more)

### Community 25 - "open_invitation"
Cohesion: 0.17
Nodes (18): download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable(), load_with() (+10 more)

### Community 26 - "Tray"
Cohesion: 0.18
Nodes (7): Desktop, select_application(), select_file(), footer_keeps_primary_on_the_right_and_wraps_without_overflow(), field(), field_label(), right_actions()

### Community 27 - "AccessChange"
Cohesion: 0.15
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 28 - "AccessState"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 29 - "authorized_session"
Cohesion: 0.12
Nodes (6): Action, Quit, hide(), restore(), Tray, visible()

### Community 30 - "install-invitations.sh"
Cohesion: 0.13
Nodes (6): draw_crown(), HOVER_DURATION, paint_notice(), Toast, TOAST_LIFETIME, TOAST_MOTION

### Community 31 - "install-server.sh"
Cohesion: 0.15
Nodes (12): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+4 more)

### Community 32 - "stop-client.ps1"
Cohesion: 0.25
Nodes (18): Node, auto_group_skips_dead_members_and_respects_stop(), configuration(), entry(), fields(), imports_group_without_provider_side_effects(), initial_member(), json_entries() (+10 more)

### Community 33 - "build-release.ps1"
Cohesion: 0.15
Nodes (10): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterCache, AdapterConfig, available_name(), forward(), Network, Local (+2 more)

### Community 35 - "ssh-tunnel"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 36 - "Profiles"
Cohesion: 0.24
Nodes (11): icon(), list_picker(), progress(), report_table(), error_color(), mint(), first_frame_keeps_app_colors_when_windows_reports_the_opposite_theme(), text_color() (+3 more)

### Community 37 - "Vpn"
Cohesion: 0.28
Nodes (6): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), service_main()

### Community 38 - "Ipv4Prefix"
Cohesion: 0.20
Nodes (12): click(), Demo, Connecting, Disconnecting, demo_never_runs_profile_actions(), Offline, Online, Home (+4 more)

### Community 39 - "serve_connection"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 41 - "config.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 42 - "elevation.rs"
Cohesion: 0.22
Nodes (13): BAD, download_as(), EMPTY, FETCH, parse(), prepare(), prepare_with(), selected_link() (+5 more)

### Community 43 - "exchange"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 45 - "rkn-progress.py"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 46 - "site.js"
Cohesion: 0.19
Nodes (5): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener

### Community 47 - "change_access"
Cohesion: 0.29
Nodes (6): attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile

### Community 48 - "Log"
Cohesion: 0.24
Nodes (12): configuration(), probe(), service_configuration(), Child, imports_links_and_lists(), loopback_vless_data_transfer(), probe_requires_authenticated_vless_and_http_204(), progress_tracks_each_probe_separately() (+4 more)

### Community 49 - "create_listener"
Cohesion: 0.18
Nodes (3): CpuTimes, Log, Trace

### Community 50 - "serve_apps"
Cohesion: 0.15
Nodes (3): FILE_LOCK, NEXT_SESSION, SAMPLE_INTERVAL

### Community 51 - "AccessState"
Cohesion: 0.16
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 54 - "Ipv4Routing"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 55 - "install-invitations.sh"
Cohesion: 0.21
Nodes (8): check(), launch(), reach(), Report, Port, Sites, SiteReport, single_port()

### Community 56 - "install-server.sh"
Cohesion: 0.19
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 57 - "stop-client.ps1"
Cohesion: 0.14
Nodes (11): Mode, Awg, Socks5, SystemVpn, Vless, Appearance, mode_name(), ProfileGroup (+3 more)

### Community 58 - "launch-scripts/postinstall"
Cohesion: 0.21
Nodes (9): Key, Latency, Measurement, Https, Tcp, probe_id(), ProbeEvent, Done (+1 more)

### Community 59 - "scripts/postinstall"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 60 - "package.sh"
Cohesion: 0.23
Nodes (6): Desktop, routing_fields(), dialog_frame(), input_frame(), rounded(), surface()

### Community 61 - "sign-update.sh"
Cohesion: 0.38
Nodes (4): hit(), local(), action_row(), paint_action_icon()

### Community 62 - "build-diagnostics.ps1"
Cohesion: 0.15
Nodes (5): FETCH, MAX_BYTES, Command, CommandExt, TunnelJob

### Community 63 - "build-release.ps1"
Cohesion: 0.21
Nodes (9): profile_subtitle(), Subtitle, subtitle_follows_the_main_strip_with_a_one_pass_late_update(), SubtitleSlide, Technology, Awg, OpenFlux, Ssh (+1 more)

### Community 64 - "install-invitations.sh"
Cohesion: 0.26
Nodes (3): Bridge, https(), Prepared

### Community 66 - "launch-scripts/postinstall"
Cohesion: 0.45
Nodes (6): Desktop, home_methods_keep_one_profile_and_owner(), Method, Flux, Profile, protocol_choice_survives_reload_per_server()

### Community 67 - "scripts/postinstall"
Cohesion: 0.20
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 68 - "network-service.ps1"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 69 - "ssh-tunnel"
Cohesion: 0.29
Nodes (6): compact_name(), emoji_svg(), name_text(), name_tip(), short_name(), renders_flag_and_infinity_as_images()

### Community 70 - "ProfileTab"
Cohesion: 0.20
Nodes (6): AwgPeer, MAX_APPS, MAX_ROUTES, migrates_bom_profile_and_reopens_multiple_profiles(), read_json(), split_routes_normalize_prefixes_and_reject_invalid_cidrs()

### Community 71 - "adapter_label"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 72 - "install-invitations.sh"
Cohesion: 0.18
Nodes (10): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, AccessState, Active, Expired (+2 more)

### Community 73 - "install-server.sh"
Cohesion: 0.22
Nodes (8): host_tabs_keep_ssh_login_but_import_never_receives_password(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless, Invite, Ssh

### Community 75 - "launch-scripts/postinstall"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 76 - "scripts/postinstall"
Cohesion: 0.28
Nodes (4): is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW()

### Community 77 - "package.sh"
Cohesion: 0.29
Nodes (3): setup_progress_keeps_the_final_response(), setup_server(), SetupProgress

### Community 78 - "sign-update.sh"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 79 - "build-diagnostics.ps1"
Cohesion: 0.29
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 80 - "build-release.ps1"
Cohesion: 0.32
Nodes (3): Artwork, Assets, windows_allows_motion()

### Community 82 - "ProfileTab"
Cohesion: 0.38
Nodes (5): Route, Empty, Flux, Native, Ssh

### Community 84 - "scripts/postinstall"
Cohesion: 0.33
Nodes (7): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), run(), service_pid(), wide()

### Community 85 - "package.sh"
Cohesion: 0.40
Nodes (3): UpdateJob, Check, Download

### Community 86 - "sign-update.sh"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

### Community 88 - "openflux.ps1"
Cohesion: 0.50
Nodes (4): PreferredMethod, LinkedSsh, Native, OpenFlux

### Community 89 - "ssh-tunnel"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

### Community 90 - "sshvpn.local/net"
Cohesion: 0.50
Nodes (3): PAGE, SCENES, settings_gallery_applies_and_restores_appearance()

## Knowledge Gaps
- **90 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+85 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 506 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `vpn_service.rs` to `Client`, `instance.rs`, `tunnel.rs`, `tray.rs`, `vpn_log.rs`, `AccessEntry`, `Profile`, `updater.rs`, `service_main`, `ServiceRequest`, `Picker`, `install-server.sh`, `Profiles`, `tools-zapret.ps1`, `elevation.rs`, `read_packets`, `install-invitations.sh`, `stop-client.ps1`, `launch-scripts/postinstall`, `ProfileTab`, `package.sh`, `openflux.ps1`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._
- **Are the 14 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 14 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _90 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.050917336631622345 - nodes in this community are weakly interconnected._
- **Why does `Desktop` connect `read_packets` to `instance.rs`, `vpn_service.rs`, `app_tunnel.rs`, `Channel`, `tray.rs`, `vpn_log.rs`, `Profile`, `.begin`, `ServiceRequest`, `Picker`, `open_invitation`, `authorized_session`, `install-invitations.sh`, `install-server.sh`, `Ipv4Prefix`, `tools-zapret.ps1`, `site.js`, `stop-client.ps1`, `launch-scripts/postinstall`, `build-release.ps1`, `package.sh`, `build-release.ps1`, `ProfileTab`, `launch-scripts/postinstall`, `package.sh`, `ssh-tunnel`?**
  _High betweenness centrality (0.055) - this node is a cross-community bridge._
- **Are the 23 inferred relationships involving `Client` (e.g. with `.poll()` and `.show()`) actually correct?**
  _`Client` has 23 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07142857142857142 - nodes in this community are weakly interconnected._