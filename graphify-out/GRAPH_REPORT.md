# Graph Report - sshvpnproject  (2026-12-28)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2313 nodes · 6412 edges · 125 communities (96 shown, 29 thin omitted)
- Extraction: 79% EXTRACTED · 21% INFERRED · 0% AMBIGUOUS · INFERRED: 1323 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `985e8f8a`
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
- package.sh
- sign-update.sh
- network-service.ps1
- openflux.ps1
- ssh-tunnel
- sshvpn.local/net
- Profiles
- package.sh
- sign-update.sh
- build-release.ps1
- network-service.ps1
- openflux.ps1
- ssh-tunnel
- build-diagnostics.ps1
- build-release.ps1
- network-service.ps1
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
- sshvpn.local/net
- sign-update.sh
- report
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 96 edges
2. `muted()` - 79 edges
3. `Client` - 69 edges
4. `tr()` - 66 edges
5. `text_color()` - 65 edges
6. `Desktop` - 48 edges
7. `rail()` - 47 edges
8. `layout_fixture()` - 45 edges
9. `compact_pill()` - 38 edges
10. `accent()` - 37 edges

## Surprising Connections (you probably didn't know these)
- `policies()` --calls--> `call()`  [INFERRED]
  server/pools_smoke.py → server/cascade.py
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs
- `field_edges_contrast_with_fill_in_both_themes()` --calls--> `input_frame()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `ru_exclusion_shows_the_saved_state_when_editing_is_disabled()` --calls--> `ru_exclusion_control()`  [INFERRED]
  src/ui/tests.rs → src/ui/routing.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`

## Communities (125 total, 29 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (59): choices(), error(), Exit, exit_action(), exit_address(), Editor, Panel, section_break() (+51 more)

### Community 1 - "vpn.rs"
Cohesion: 0.05
Nodes (32): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), check() (+24 more)

### Community 2 - "Client"
Cohesion: 0.09
Nodes (47): action_note(), activity(), activity_icon(), animated_flag(), animated_modal(), badge(), busy_action(), Cells (+39 more)

### Community 3 - "instance.rs"
Cohesion: 0.15
Nodes (35): progress(), report_table(), strategy_table(), accent(), accent_fill(), border(), diagram(), tile() (+27 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.05
Nodes (14): bounded_output(), HELLO, MULTI_HELLO, read_greeting(), INVITED_VPN_COMMAND, multi_vpn_rejects_addresses_outside_session_slots(), OWNER_VPN_COMMAND, powershell() (+6 more)

### Community 5 - "ru_ranges.rs"
Cohesion: 0.06
Nodes (28): SSHList, -isFlipped, SSHMenuButton, -acceptsFirstMouse, -hitTest, -mouseEntered, -mouseExited, -stylehover (+20 more)

### Community 6 - "app_tunnel.rs"
Cohesion: 0.11
Nodes (24): Desktop, method_preview(), profile_subtitle(), route_description(), Subtitle, subtitle_follows_the_main_strip_with_a_one_pass_late_update(), SubtitleSlide, only_direct_selection_moves_highlight() (+16 more)

### Community 7 - "invite_ui.rs"
Cohesion: 0.05
Nodes (17): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, create_listener(), listener(), listener_acl(), MAX_REQUEST, named_pipe_transfers_config_and_cleanup_status() (+9 more)

### Community 8 - "invites.rs"
Cohesion: 0.09
Nodes (19): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), interface_bytes() (+11 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.10
Nodes (23): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+15 more)

### Community 10 - "Channel"
Cohesion: 0.12
Nodes (32): amnezia_link(), amnezia_qr_at_byte_capacity(), cascade_peer(), device_os(), Job, lang(), local_peer(), make_profile() (+24 more)

### Community 11 - "profiles.rs"
Cohesion: 0.12
Nodes (10): Desktop, select_application(), select_file(), tr(), field_feedback(), field(), form_field(), input_frame() (+2 more)

### Community 12 - "tray.rs"
Cohesion: 0.11
Nodes (15): Desktop, details_button(), Picker, Desktop, compact_name(), emoji_svg(), latency_label(), name_text() (+7 more)

### Community 13 - "vpn_log.rs"
Cohesion: 0.09
Nodes (13): AdapterCache, forward(), Network, Local, Service, Status, ConfiguringAdapter, Ready (+5 more)

### Community 14 - "AccessEntry"
Cohesion: 0.15
Nodes (25): assign(), client_id(), command(), connect(), call(), destination(), device_rules(), discover() (+17 more)

### Community 15 - "Profile"
Cohesion: 0.09
Nodes (25): background_install_merges_latest_profiles_and_keeps_selection(), check_routing_transition(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), connection_labels_clear_the_switch_in_both_languages(), crown_follows_saved_owner_across_protocols(), dashboard_and_editor_paint_the_figma_assets(), field_edges_contrast_with_fill_in_both_themes() (+17 more)

### Community 16 - ".begin"
Cohesion: 0.15
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 17 - "Tunnel"
Cohesion: 0.10
Nodes (27): change_access(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER, invitation_accepts_combined_and_legacy_formats(), INVITATION_INSTALLER, INVITATIONS_MISSING, INVITATIONS_REQUIRED (+19 more)

### Community 18 - "updater.rs"
Cohesion: 0.09
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, SYNCHRONIZE

### Community 19 - "askpass.rs"
Cohesion: 0.13
Nodes (12): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+4 more)

### Community 20 - "service_main"
Cohesion: 0.09
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 21 - "redeem"
Cohesion: 0.16
Nodes (15): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterConfig, add_address(), available_name(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface() (+7 more)

### Community 23 - "Picker"
Cohesion: 0.18
Nodes (7): info(), install(), installer(), manage(), service(), flux_action(), Channel

### Community 24 - "exchange"
Cohesion: 0.12
Nodes (12): card(), landscape(), PowerState, Busy, Empty, Offline, Online, scenery() (+4 more)

### Community 25 - "open_invitation"
Cohesion: 0.20
Nodes (19): Ipv4Routing, MAX_ROUTES, RouteSite, apply(), Batch, Catalog, catalog(), dns_site() (+11 more)

### Community 26 - "Tray"
Cohesion: 0.15
Nodes (14): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, linked(), managed_peer_uses_owner_instead_of_public_endpoint() (+6 more)

### Community 27 - "AccessChange"
Cohesion: 0.15
Nodes (15): Profiles, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), Login, migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext(), pair(), Profiles (+7 more)

### Community 28 - "AccessState"
Cohesion: 0.15
Nodes (4): Counts, loopback_counts_both_directions_and_releases_port(), Relay, Stream

### Community 29 - "authorized_session"
Cohesion: 0.16
Nodes (9): change(), containers(), create_replacement(), discover(), docker(), inventory(), manage(), update() (+1 more)

### Community 30 - "install-invitations.sh"
Cohesion: 0.12
Nodes (13): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, main() (+5 more)

### Community 31 - "install-server.sh"
Cohesion: 0.13
Nodes (10): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+2 more)

### Community 32 - "stop-client.ps1"
Cohesion: 0.17
Nodes (18): download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable(), load_with() (+10 more)

### Community 33 - "build-release.ps1"
Cohesion: 0.11
Nodes (6): Action, Quit, hide(), restore(), Tray, visible()

### Community 34 - "network-service.ps1"
Cohesion: 0.14
Nodes (11): changed(), flag_invalid(), mark_done(), RowChange, showing_done(), Desktop, routing_fields(), ru_exclusion_control() (+3 more)

### Community 35 - "ssh-tunnel"
Cohesion: 0.23
Nodes (19): Node, unpack(), unpack_feed(), auto_group_skips_dead_members_and_respects_stop(), entry(), fallback_time(), fields(), imports_group_without_provider_side_effects() (+11 more)

### Community 36 - "Profiles"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 37 - "Vpn"
Cohesion: 0.18
Nodes (11): client_config(), device_name(), fields(), install(), manage(), execute(), put(), sync() (+3 more)

### Community 38 - "Ipv4Prefix"
Cohesion: 0.18
Nodes (19): announcement(), download_as(), feed(), prepare(), prepare_with(), selected_link(), Child, encrypted_json_subscription_selects_a_group() (+11 more)

### Community 39 - "serve_connection"
Cohesion: 0.10
Nodes (6): HOVER_DURATION, localized_notice(), soft(), Toast, TOAST_LIFETIME, TOAST_MOTION

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.15
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 41 - "config.go"
Cohesion: 0.12
Nodes (4): claim(), Command, ManagedChild, TunnelJob

### Community 42 - "elevation.rs"
Cohesion: 0.17
Nodes (13): Desktop, hide(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide(), ssh_menu_needs_stats() (+5 more)

### Community 43 - "exchange"
Cohesion: 0.16
Nodes (15): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input() (+7 more)

### Community 44 - "system_program"
Cohesion: 0.26
Nodes (7): addresses_stay_hidden_until_details_clicked(), Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection(), service_main()

### Community 45 - "rkn-progress.py"
Cohesion: 0.16
Nodes (6): AwgPeer, Ipv4Prefix, MAX_APPS, migrates_bom_profile_and_reopens_multiple_profiles(), read_json(), split_routes_normalize_prefixes_and_reject_invalid_cidrs()

### Community 46 - "site.js"
Cohesion: 0.19
Nodes (8): command(), Connected, error(), Request, serve(), Tunnel, validate(), control()

### Community 47 - "change_access"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 48 - "Log"
Cohesion: 0.13
Nodes (14): draw_crown(), external_awg_commands_wait_for_confirmation(), body_slide_tracks_selection_in_both_directions(), closing_modal_fades_and_blocks_the_page_until_finished(), copy_full_error_without_dismissing(), home_subscription_details_toggle(), management_shows_only_current_server_credentials_and_services(), notices_do_not_shift_or_block_profile_controls() (+6 more)

### Community 49 - "create_listener"
Cohesion: 0.18
Nodes (9): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, last_connection_uses_moscow_time_across_day_boundaries() (+1 more)

### Community 50 - "serve_apps"
Cohesion: 0.21
Nodes (14): BAD, configuration(), EMPTY, fallback_time(), FETCH, parse(), probe(), response_ms() (+6 more)

### Community 51 - "AccessState"
Cohesion: 0.24
Nodes (7): Desktop, Home, Method, Switch, Node, Profile, Protocol

### Community 53 - "uplinkBind"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 55 - "install-invitations.sh"
Cohesion: 0.26
Nodes (8): XrayTests, existing_link(), generate(), install(), link(), owned_state(), run(), validate()

### Community 56 - "install-server.sh"
Cohesion: 0.18
Nodes (9): Key, Latency, Measurement, Https, Tcp, ProbeEvent, Done, Started (+1 more)

### Community 57 - "stop-client.ps1"
Cohesion: 0.23
Nodes (5): icon(), profile_share_button(), service_actions(), shared_controls_pointer_states_and_dropdown_at_700(), compact_pill()

### Community 58 - "launch-scripts/postinstall"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 59 - "scripts/postinstall"
Cohesion: 0.23
Nodes (7): adapter_sample(), format_rate(), Meter, paint(), Rates, Sample, speed_units()

### Community 60 - "package.sh"
Cohesion: 0.21
Nodes (10): GAP, HEIGHT, list(), list_picker(), popup(), PROFILE_HEIGHT, Rows, Profiles (+2 more)

### Community 61 - "sign-update.sh"
Cohesion: 0.21
Nodes (9): check_network(), configure_server(), exchange(), exchange_tracked(), request(), setup_progress_keeps_the_final_response(), setup_server(), SetupProgress (+1 more)

### Community 62 - "build-diagnostics.ps1"
Cohesion: 0.16
Nodes (6): networks(), waitAWG(), TestXrayBridge(), localBridge, profile, request

### Community 63 - "build-release.ps1"
Cohesion: 0.15
Nodes (13): detect_import(), first_import_source(), host_tabs_keep_ssh_login_but_import_never_receives_password(), ProfileSource, HostAwg, HostVless, ImportAwg, ImportVless (+5 more)

### Community 65 - "stop-client.ps1"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 66 - "launch-scripts/postinstall"
Cohesion: 0.18
Nodes (10): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, Imported (+2 more)

### Community 67 - "scripts/postinstall"
Cohesion: 0.21
Nodes (5): InviteUi, Operation, Import, Manage, Share

### Community 68 - "network-service.ps1"
Cohesion: 0.28
Nodes (7): cipher(), decrypt(), encrypt(), random(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 69 - "ssh-tunnel"
Cohesion: 0.17
Nodes (4): BAD, HIDDEN, Link, Transport

### Community 70 - "ProfileTab"
Cohesion: 0.22
Nodes (9): parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake(), TestVLESSConfig() (+1 more)

### Community 71 - "adapter_label"
Cohesion: 0.18
Nodes (7): FETCH, get(), MAX_BYTES, request(), subscription(), CommandExt, fetch()

### Community 72 - "install-invitations.sh"
Cohesion: 0.17
Nodes (9): mode_label(), credentials_and_editable_logins_are_distinct(), only_admin_with_credentials_can_be_added(), Mode, Awg, Socks5, SystemVpn, Vless (+1 more)

### Community 73 - "install-server.sh"
Cohesion: 0.22
Nodes (9): zapret_check_keeps_strategy_section_in_place(), Access, GAP, HEADER, lang(), one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING, save_credentials() (+1 more)

### Community 75 - "launch-scripts/postinstall"
Cohesion: 0.29
Nodes (3): Bridge, https(), Prepared

### Community 76 - "scripts/postinstall"
Cohesion: 0.18
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 77 - "package.sh"
Cohesion: 0.27
Nodes (7): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), installed_dir(), prefer_bundled_helper_over_installed_copy()

### Community 78 - "sign-update.sh"
Cohesion: 0.24
Nodes (6): domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 80 - "build-release.ps1"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 81 - "uplinkBind"
Cohesion: 0.36
Nodes (8): atomic(), guest(), guest_device(), guest_main(), locked(), personal(), pools(), provision()

### Community 82 - "ProfileTab"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 83 - "launch-scripts/postinstall"
Cohesion: 0.20
Nodes (6): Appearance, IdleReturn, INTERVALS, PAGE, SCENES, settings_gallery_applies_and_restores_appearance()

### Community 84 - "scripts/postinstall"
Cohesion: 0.18
Nodes (5): Demo, Connecting, Disconnecting, Offline, Online

### Community 85 - "package.sh"
Cohesion: 0.22
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 86 - "sign-update.sh"
Cohesion: 0.24
Nodes (5): is_admin(), IsUserAnAdmin(), run_as_admin(), ShellExecuteW(), launch()

### Community 87 - "network-service.ps1"
Cohesion: 0.38
Nodes (6): Config, example(), real_loopback(), run(), service_rejects_configuration_injection(), test_exe()

### Community 88 - "openflux.ps1"
Cohesion: 0.25
Nodes (3): change(), policies(), rule()

### Community 89 - "ssh-tunnel"
Cohesion: 0.39
Nodes (7): attach_running(), Container, Inventory, only_a_successful_empty_check_allows_installation(), Reply, unique_running(), script()

### Community 92 - "package.sh"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 93 - "sign-update.sh"
Cohesion: 0.25
Nodes (7): Action, List, Remove, Restart, Start, Stop, Update

### Community 98 - "openflux.ps1"
Cohesion: 0.29
Nodes (3): Artwork, Assets, windows_allows_motion()

### Community 99 - "ssh-tunnel"
Cohesion: 0.43
Nodes (5): Route, Empty, Flux, Native, Ssh

### Community 100 - "build-diagnostics.ps1"
Cohesion: 0.43
Nodes (5): Job, Reply, Service, service_details(), service_rows_fit_the_panel_and_align_statuses()

### Community 101 - "build-release.ps1"
Cohesion: 0.33
Nodes (6): Action, Create, Rename, Revoke, Rotate, Dialog

### Community 102 - "network-service.ps1"
Cohesion: 0.33
Nodes (6): Signal, Failed, Offline, Online, Pending, Unknown

### Community 103 - "uplinkBind"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 104 - "install-invitations.sh"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 105 - "install-server.sh"
Cohesion: 0.40
Nodes (5): Technology, Awg, OpenFlux, Ssh, Vless

### Community 106 - "stop-client.ps1"
Cohesion: 0.40
Nodes (5): ProfileTab, Cascade, Connection, Routing, Users

### Community 107 - "launch-scripts/postinstall"
Cohesion: 0.40
Nodes (3): UpdateJob, Check, Download

## Knowledge Gaps
- **109 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-mouseEntered`, `-mouseExited` (+104 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 572 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **29 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `Channel` to `ui.rs`, `vpn.rs`, `Client`, `app_tunnel.rs`, `tunnel.rs`, `profiles.rs`, `tray.rs`, `Tunnel`, `askpass.rs`, `ServiceRequest`, `open_invitation`, `Tray`, `AccessChange`, `install-invitations.sh`, `install-server.sh`, `Ipv4Prefix`, `elevation.rs`, `rkn-progress.py`, `serve_apps`, `install-server.sh`, `stop-client.ps1`, `sign-update.sh`, `install-invitations.sh`, `launch-scripts/postinstall`, `install-invitations.sh`, `install-server.sh`, `build-diagnostics.ps1`, `ssh-tunnel`, `sshvpn.local/net`, `Profiles`, `build-diagnostics.ps1`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 16 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 16 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _109 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05354691075514874 - nodes in this community are weakly interconnected._
- **Why does `Desktop` connect `install-invitations.sh` to `vpn.rs`, `instance.rs`, `app_tunnel.rs`, `Channel`, `profiles.rs`, `Profile`, `updater.rs`, `ServiceRequest`, `open_invitation`, `stop-client.ps1`, `build-release.ps1`, `serve_connection`, `elevation.rs`, `exchange`, `AccessState`, `install-server.sh`, `sign-update.sh`, `build-release.ps1`, `scripts/postinstall`, `install-server.sh`, `sign-update.sh`, `build-diagnostics.ps1`, `launch-scripts/postinstall`, `scripts/postinstall`, `Profiles`, `openflux.ps1`, `ssh-tunnel`, `install-server.sh`, `stop-client.ps1`, `launch-scripts/postinstall`?**
  _High betweenness centrality (0.055) - this node is a cross-community bridge._
- **Are the 73 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 73 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.053208137715179966 - nodes in this community are weakly interconnected._