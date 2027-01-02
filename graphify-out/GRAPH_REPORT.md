# Graph Report - sshvpn-client  (2027-01-02)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2354 nodes · 6552 edges · 114 communities (94 shown, 20 thin omitted)
- Extraction: 80% EXTRACTED · 20% INFERRED · 0% AMBIGUOUS · INFERRED: 1315 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- l
- vless.rs
- Mode
- muted
- services.rs
- SSHQuickMenu
- widgets.rs
- vpn.rs
- tr
- ui/tests.rs
- vpn_service.rs
- tools.rs
- invites.rs
- cascade.py
- .page
- tunnel.rs
- SavedProfile
- Client
- Ipv4Routing
- updater.rs
- InviteUi
- cascade_smoke.py
- app_tunnel.rs
- ui.rs
- network.rs
- vpn_log.rs
- motion_enabled
- vault.rs
- .subscription_table
- src/openflux.rs
- ru_ranges.rs
- ui/openflux.rs
- services.py
- Ipv4Addr
- socks_meter.rs
- click
- guard.rs
- awg.py
- tray.rs
- .show
- awg.rs
- instance.rs
- menu.rs
- with
- io
- client.rs
- SetupProgress
- running_apps.rs
- profiles.rs
- Desktop
- testing.T
- Manager
- .zapret
- openflux.py
- uplink_darwin.go
- json
- AccessEntry
- service.c
- zapret_darwin.go
- WindowsTunnel
- main.go
- rotated
- Desktop
- home.rs
- paint
- Vpn
- Channel
- stdio
- main.rs
- vpn_common.rs
- service_main
- compact_pill
- awg_import.rs
- Session
- mac/credentials.rs
- write
- pathbuf
- Target
- settings.rs
- instant
- duration
- tools-zapret.ps1
- protection.rs
- super
- status_light
- Policy
- ServiceRequest
- popup
- src/credentials.rs
- .update
- config.go
- elevation.rs
- site.js
- name_text
- .start
- engine
- AccessChange
- Install
- uplinkBind
- install-invitations.sh
- install-server.sh
- package.sh
- sign-update.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `SavedProfile` - 96 edges
2. `muted()` - 77 edges
3. `Client` - 70 edges
4. `tr()` - 66 edges
5. `text_color()` - 63 edges
6. `Desktop` - 49 edges
7. `layout_fixture()` - 47 edges
8. `rail()` - 46 edges
9. `compact_pill()` - 38 edges
10. `accent()` - 36 edges

## Surprising Connections (you probably didn't know these)
- `transition_eases_to_rest_and_respects_disabled_motion()` --calls--> `enter_progress()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `switch_dialog_requires_explicit_confirmation()` --calls--> `switch_dialog()`  [INFERRED]
  src/ui/home/tests.rs → src/ui/home.rs
- `sidebar_reverses_without_jumping()` --calls--> `sidebar_body()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `intermediate_slides_ignore_clicks_without_dimming()` --calls--> `screen_strip()`  [INFERRED]
  src/ui/tests.rs → src/ui/widgets.rs
- `translated_auth_and_confirmation()` --calls--> `tr()`  [INFERRED]
  src/ui/tests.rs → src/ui/i18n.rs

## Import Cycles
- 2-file cycle: `src/profiles.rs -> src/profiles/selection.rs -> src/profiles.rs`

## Communities (114 total, 20 thin omitted)

### Community 0 - "l"
Cohesion: 0.07
Nodes (43): choices(), error(), Exit, exit_address(), Editor, Panel, section_break(), Source (+35 more)

### Community 1 - "vless.rs"
Cohesion: 0.06
Nodes (56): announcement(), BAD, configuration(), download_as(), EMPTY, feed(), FETCH, Key (+48 more)

### Community 2 - "Mode"
Cohesion: 0.05
Nodes (41): Profiles, SavedProfile, attaching_to_running_server_preserves_selected_method_and_issued_devices(), device(), one_server_keeps_each_method_and_ssh_login_across_restarts(), owner(), Profiles, SavedProfile (+33 more)

### Community 3 - "muted"
Cohesion: 0.11
Nodes (36): accent(), accent_fill(), border(), diagram(), tile(), route_summary(), item(), list() (+28 more)

### Community 4 - "services.rs"
Cohesion: 0.05
Nodes (35): exchange(), attach_running(), Check, Container, Inventory, only_a_successful_empty_check_allows_installation(), Reply, unique_running() (+27 more)

### Community 5 - "SSHQuickMenu"
Cohesion: 0.06
Nodes (28): SSHList, -isFlipped, SSHMenuButton, -acceptsFirstMouse, -hitTest, -mouseEntered, -mouseExited, -stylehover (+20 more)

### Community 6 - "widgets.rs"
Cohesion: 0.13
Nodes (36): action_note(), activity(), activity_icon(), animated_flag(), busy_action(), Cells, control(), count_heading() (+28 more)

### Community 7 - "vpn.rs"
Cohesion: 0.05
Nodes (9): INVITED_VPN_COMMAND, OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout(), read_packets(), Traffic (+1 more)

### Community 8 - "tr"
Cohesion: 0.13
Nodes (20): Desktop, method_preview(), route_description(), tr(), Desktop, routing_fields(), ru_exclusion_control(), only_direct_selection_moves_highlight() (+12 more)

### Community 9 - "ui/tests.rs"
Cohesion: 0.09
Nodes (32): cascade_menu_and_route_labels_fit_narrow_windows(), shared_dropdowns_at_700_in_both_themes(), external_awg_commands_wait_for_confirmation(), background_install_merges_latest_profiles_and_keeps_selection(), check_routing_transition(), compact_notices_wait_for_a_visible_slot(), compact_routes_keep_actions_in_view(), connection_labels_clear_the_switch_in_both_languages() (+24 more)

### Community 10 - "vpn_service.rs"
Cohesion: 0.06
Nodes (11): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), authorized_session(), CLIENT_ACCESS, console_process(), MAX_REQUEST, PIPE, PIPE_BUFFER (+3 more)

### Community 11 - "tools.rs"
Cohesion: 0.10
Nodes (22): check(), launch(), reach(), Report, Port, Sites, SiteReport, urls() (+14 more)

### Community 12 - "invites.rs"
Cohesion: 0.09
Nodes (30): change_access(), check_network(), first_setup_installs_missing_components_and_manual_update_checks_versions(), generate(), HANDLER, invitation_accepts_combined_and_legacy_formats(), INVITATION_INSTALLER, INVITATIONS_MISSING (+22 more)

### Community 13 - "cascade.py"
Cohesion: 0.14
Nodes (29): assign(), client_id(), command(), connect(), destination(), device_rules(), discover(), endpoint() (+21 more)

### Community 14 - ".page"
Cohesion: 0.14
Nodes (8): exit_action(), Desktop, footer_keeps_primary_on_the_right_and_wraps_without_overflow(), action_row(), field(), form_field(), right_actions(), text_input()

### Community 15 - "tunnel.rs"
Cohesion: 0.13
Nodes (11): CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), owns_socks_listener(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error() (+3 more)

### Community 16 - "SavedProfile"
Cohesion: 0.16
Nodes (28): amnezia_link(), amnezia_qr_at_byte_capacity(), cascade_peer(), device_os(), lang(), local_peer(), make_profile(), Peer (+20 more)

### Community 17 - "Client"
Cohesion: 0.14
Nodes (4): Client, credentials_and_editable_logins_are_distinct(), only_admin_with_credentials_can_be_added(), Profiles

### Community 18 - "Ipv4Routing"
Cohesion: 0.16
Nodes (20): Ipv4Routing, RouteSite, apply(), Batch, Catalog, catalog(), dns_site(), domain() (+12 more)

### Community 19 - "updater.rs"
Cohesion: 0.15
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 20 - "InviteUi"
Cohesion: 0.11
Nodes (14): access_row(), access_rows_keep_compact_height_and_show_status(), AccessAction, Ask, Cancel, Confirm, None, InviteUi (+6 more)

### Community 21 - "cascade_smoke.py"
Cohesion: 0.10
Nodes (7): call(), execute(), fail_second_client(), own_policy(), change(), policies(), rule()

### Community 22 - "app_tunnel.rs"
Cohesion: 0.13
Nodes (8): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), browsing_another_profile_keeps_the_last_quick_connection_target()

### Community 23 - "ui.rs"
Cohesion: 0.09
Nodes (10): Artwork, Assets, draw_crown(), select_application(), select_file(), HOVER_DURATION, localized_notice(), dashboard_and_editor_paint_the_figma_assets() (+2 more)

### Community 24 - "network.rs"
Cohesion: 0.11
Nodes (15): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), interface_bytes() (+7 more)

### Community 25 - "vpn_log.rs"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 26 - "motion_enabled"
Cohesion: 0.12
Nodes (13): changed(), field_feedback(), flag_invalid(), mark_done(), RowChange, showing_done(), paint_notice(), closing_modal_fades_and_blocks_the_page_until_finished() (+5 more)

### Community 27 - "vault.rs"
Cohesion: 0.13
Nodes (17): Authentication, Key, Password, invalid(), keeps_custom_profiles_and_fails_closed_on_corrupt_vault(), Login, migrates_pair_without_losing_access_or_rewriting_unchanged_vault(), owner_reuse_compares_plaintext_not_randomized_ciphertext() (+9 more)

### Community 28 - ".subscription_table"
Cohesion: 0.17
Nodes (11): local(), Desktop, details_button(), Desktop, latency_color(), latency_label(), node_hint(), Desktop (+3 more)

### Community 29 - "src/openflux.rs"
Cohesion: 0.14
Nodes (11): BAD, Config, example(), HIDDEN, Link, real_loopback(), run(), service_rejects_configuration_injection() (+3 more)

### Community 30 - "ru_ranges.rs"
Cohesion: 0.15
Nodes (19): prefixes(), download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable() (+11 more)

### Community 31 - "ui/openflux.rs"
Cohesion: 0.16
Nodes (15): same_server(), cache(), candidate(), connect(), ipv6_and_unrelated_ssh_accounts(), Job, linked(), managed_peer_uses_owner_instead_of_public_endpoint() (+7 more)

### Community 32 - "services.py"
Cohesion: 0.16
Nodes (9): change(), containers(), create_replacement(), discover(), docker(), inventory(), manage(), update() (+1 more)

### Community 33 - "Ipv4Addr"
Cohesion: 0.19
Nodes (12): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket() (+4 more)

### Community 34 - "socks_meter.rs"
Cohesion: 0.15
Nodes (4): Counts, loopback_counts_both_directions_and_releases_port(), Relay, Stream

### Community 35 - "click"
Cohesion: 0.13
Nodes (19): click(), demo_never_runs_profile_actions(), home_first_run_opens_profile_creator(), home_methods_keep_one_profile_and_owner(), home_uses_last_then_explicit_selection_without_autoconnect(), idle_frame(), idle_return_can_be_disabled_and_reenabled_with_a_custom_interval(), idle_return_uses_root_slide_and_resets_on_input() (+11 more)

### Community 36 - "guard.rs"
Cohesion: 0.11
Nodes (13): dns_adapter_has_no_default_route_or_plaintext_fallback(), DNS_ALIAS, DNS_RETRY_WINDOW, Engine, GENERATION, NAME, OWNER, owner() (+5 more)

### Community 37 - "awg.py"
Cohesion: 0.17
Nodes (11): client_config(), device_name(), fields(), install(), manage(), execute(), put(), sync() (+3 more)

### Community 38 - "tray.rs"
Cohesion: 0.11
Nodes (7): Action, Quit, hide(), restore(), Tray, visible(), routing_info_click_pins_hint_without_changing_switch()

### Community 39 - ".show"
Cohesion: 0.19
Nodes (14): zapret_check_keeps_strategy_section_in_place(), card(), Access, GAP, HEADER, lang(), one_server_keeps_owner_separate_from_device_and_other_logins(), PADDING (+6 more)

### Community 40 - "awg.rs"
Cohesion: 0.15
Nodes (7): command(), Connected, error(), Request, serve(), Tunnel, validate()

### Community 41 - "instance.rs"
Cohesion: 0.12
Nodes (4): create_event(), create_event_with_descriptor(), Listener, SYNCHRONIZE

### Community 42 - "menu.rs"
Cohesion: 0.15
Nodes (14): Desktop, hide(), mode_label(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide() (+6 more)

### Community 43 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 44 - "io"
Cohesion: 0.11
Nodes (4): claim(), Command, ManagedChild, TunnelJob

### Community 45 - "client.rs"
Cohesion: 0.12
Nodes (9): ActiveProfile, Connection, Apps, Awg, OpenFlux, Socks, Vpn, logo_returns_to_connection_without_connecting() (+1 more)

### Community 46 - "SetupProgress"
Cohesion: 0.14
Nodes (7): configure_server(), exchange_tracked(), setup_progress_keeps_the_final_response(), setup_server(), SetupProgress, update_and_list(), Form

### Community 48 - "running_apps.rs"
Cohesion: 0.16
Nodes (9): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+1 more)

### Community 49 - "profiles.rs"
Cohesion: 0.15
Nodes (7): AwgPeer, Ipv4Prefix, MAX_APPS, MAX_ROUTES, migrates_bom_profile_and_reopens_multiple_profiles(), read_json(), split_routes_normalize_prefixes_and_reject_invalid_cidrs()

### Community 50 - "Desktop"
Cohesion: 0.21
Nodes (7): Desktop, Method, Route, Empty, Flux, Native, Ssh

### Community 51 - "testing.T"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 52 - "Manager"
Cohesion: 0.13
Nodes (10): Action, Create, Rename, Revoke, Rotate, Dialog, Job, Manager (+2 more)

### Community 53 - ".zapret"
Cohesion: 0.23
Nodes (9): lang(), outcome(), progress(), report_table(), strategy_table(), list_picker(), error_color(), mint() (+1 more)

### Community 54 - "openflux.py"
Cohesion: 0.23
Nodes (7): info(), install(), installer(), manage(), service(), flux_action(), Channel

### Community 55 - "uplink_darwin.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 56 - "json"
Cohesion: 0.25
Nodes (8): XrayTests, existing_link(), generate(), install(), link(), owned_state(), run(), validate()

### Community 57 - "AccessEntry"
Cohesion: 0.13
Nodes (14): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, AccessState (+6 more)

### Community 59 - "zapret_darwin.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 60 - "WindowsTunnel"
Cohesion: 0.17
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 61 - "main.go"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 62 - "rotated"
Cohesion: 0.22
Nodes (11): action_icon(), bundled_icons_render_with_clear_margins(), Icon, ICON_SIZE, glyph!, mask(), paint(), rotated() (+3 more)

### Community 63 - "Desktop"
Cohesion: 0.13
Nodes (10): Desktop, ProfileTab, Cascade, Connection, Routing, Users, Toast, UpdateJob (+2 more)

### Community 64 - "home.rs"
Cohesion: 0.14
Nodes (15): PowerState, Busy, Empty, Offline, Online, Demo, Connecting, Disconnecting (+7 more)

### Community 65 - "paint"
Cohesion: 0.23
Nodes (7): adapter_sample(), format_rate(), Meter, paint(), Rates, Sample, speed_units()

### Community 66 - "Vpn"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 67 - "Channel"
Cohesion: 0.33
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 68 - "stdio"
Cohesion: 0.15
Nodes (6): FETCH, get(), MAX_BYTES, request(), subscription(), fetch()

### Community 69 - "main.rs"
Cohesion: 0.20
Nodes (5): installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, main(), set_taskbar_identity(), set_window_icons()

### Community 70 - "vpn_common.rs"
Cohesion: 0.17
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 71 - "service_main"
Cohesion: 0.17
Nodes (10): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), report(), run(), service_main(), service_pid() (+2 more)

### Community 72 - "compact_pill"
Cohesion: 0.24
Nodes (9): icon(), profile_share_button(), subtitle_follows_the_main_strip_with_a_one_pass_late_update(), distant_methods_pass_through_each_slot_and_clip_inside_panel(), outgoing_screen_moves_without_live_controls_or_overlapping_content(), compact_pill(), dialog_frame(), dialog_title() (+1 more)

### Community 73 - "awg_import.rs"
Cohesion: 0.22
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 74 - "Session"
Cohesion: 0.22
Nodes (3): Ready, Session, Vpn

### Community 75 - "mac/credentials.rs"
Cohesion: 0.28
Nodes (7): cipher(), decrypt(), encrypt(), random(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 76 - "write"
Cohesion: 0.22
Nodes (7): Setup, domain_lists(), Editor, editor_round_trip(), normalize(), Rule, stage()

### Community 77 - "pathbuf"
Cohesion: 0.26
Nodes (6): Component, Awg, NetworkChecker, RemoteArchive, directory_is_not_an_archive(), prefer_bundled_helper_over_installed_copy()

### Community 78 - "Target"
Cohesion: 0.21
Nodes (7): installed_dir(), Target, Apps, Awg, OpenFlux, Ssh, Vless

### Community 79 - "settings.rs"
Cohesion: 0.18
Nodes (7): Appearance, Settings, IdleReturn, INTERVALS, PAGE, SCENES, settings_gallery_applies_and_restores_appearance()

### Community 82 - "duration"
Cohesion: 0.20
Nodes (4): configure(), ENDPOINT, run_helper(), TOKEN

### Community 83 - "tools-zapret.ps1"
Cohesion: 0.24
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 84 - "protection.rs"
Cohesion: 0.22
Nodes (3): State, unprotected_failure_does_not_claim_a_block(), Guard

### Community 86 - "status_light"
Cohesion: 0.27
Nodes (7): Signal, Failed, Offline, Online, Pending, Unknown, status_light()

### Community 87 - "Policy"
Cohesion: 0.29
Nodes (5): app_id(), check(), Policy, validate_filters_without_commit(), windows_app_ids_and_modes()

### Community 88 - "ServiceRequest"
Cohesion: 0.22
Nodes (10): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, OpenFlux (+2 more)

### Community 89 - "popup"
Cohesion: 0.20
Nodes (7): GAP, HEIGHT, popup(), PROFILE_HEIGHT, Rows, Profiles, Standard

### Community 90 - "src/credentials.rs"
Cohesion: 0.24
Nodes (3): decrypt(), encrypt(), transform()

### Community 91 - ".update"
Cohesion: 0.27
Nodes (3): Desktop, windows_allows_motion(), launch()

### Community 92 - "config.go"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 93 - "elevation.rs"
Cohesion: 0.28
Nodes (5): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW()

### Community 94 - "site.js"
Cohesion: 0.25
Nodes (4): canvas, figure, menu, preview

### Community 95 - "name_text"
Cohesion: 0.32
Nodes (4): emoji_svg(), name_text(), name_tip(), renders_flag_and_infinity_as_images()

### Community 96 - ".start"
Cohesion: 0.38
Nodes (4): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterConfig, available_name()

### Community 98 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 99 - "Install"
Cohesion: 0.40
Nodes (5): Install, Awg, OpenFlux, Ssh, Vless

## Knowledge Gaps
- **109 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-mouseEntered`, `-mouseExited` (+104 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 588 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SavedProfile` connect `SavedProfile` to `l`, `vless.rs`, `Mode`, `services.rs`, `tr`, `tools.rs`, `invites.rs`, `.page`, `tunnel.rs`, `Client`, `Ipv4Routing`, `vault.rs`, `.subscription_table`, `ui/openflux.rs`, `.show`, `menu.rs`, `client.rs`, `SetupProgress`, `profiles.rs`, `Manager`, `AccessEntry`, `Desktop`, `main.rs`, `compact_pill`, `engine`?**
  _High betweenness centrality (0.072) - this node is a cross-community bridge._
- **Are the 16 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `.all()`) actually correct?**
  _`SavedProfile` has 16 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _109 weakly-connected nodes found - possible missing edges._
- **Should `l` be split into smaller, more focused modules?**
  _Cohesion score 0.06758742286218043 - nodes in this community are weakly interconnected._
- **Why does `Desktop` connect `Desktop` to `vless.rs`, `Mode`, `muted`, `services.rs`, `tr`, `ui/tests.rs`, `tools.rs`, `.page`, `SavedProfile`, `Client`, `Ipv4Routing`, `InviteUi`, `cascade_smoke.py`, `ui.rs`, `motion_enabled`, `ru_ranges.rs`, `click`, `tray.rs`, `.show`, `instance.rs`, `menu.rs`, `SetupProgress`, `Desktop`, `Manager`, `.zapret`, `home.rs`, `settings.rs`, `.guard_routing`, `protection.rs`, `.update`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `muted()` (e.g. with `.preview_users()` and `.show()`) actually correct?**
  _`muted()` has 71 INFERRED edges - model-reasoned connections that need verification._
- **Should `vless.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06052393857271906 - nodes in this community are weakly interconnected._