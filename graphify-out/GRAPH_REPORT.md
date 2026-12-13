# Graph Report - sshvpn-client  (2026-12-13)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1240 nodes · 3063 edges · 68 communities (47 shown, 21 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 182 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `633e7554`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- network.rs
- SavedProfile
- ru_ranges.rs
- awg.rs
- updater.rs
- SSHQuickMenu
- vpn.rs
- menu.rs
- vpn_service.rs
- tools.rs
- vless.rs
- app_tunnel.rs
- invites.rs
- with
- running_apps.rs
- service.c
- testing.T
- vless/xray.rs
- uplink_darwin.go
- Ipv4Addr
- zapret_darwin.go
- Listener
- main.go
- awg_import.rs
- instance.rs
- vpn_common.rs
- Vpn
- Channel
- Latency
- WindowsTunnel
- mac/credentials.rs
- Log
- tunnel_job.rs
- AccessEntry
- InviteUi
- invite_ui.rs
- io
- askpass.rs
- .apply
- .connect
- ServiceRequest
- tools-zapret.ps1
- redeem
- config.go
- elevation.rs
- open_invitation
- Bridge
- AccessChange
- AccessState
- read_packets
- uplinkBind
- authorized_session
- create_listener
- install-invitations.sh
- install-server.sh
- package.sh
- sign-update.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `Desktop` - 50 edges
2. `SavedProfile` - 37 edges
3. `Client` - 36 edges
4. `tr()` - 34 edges
5. `SSHQuickMenu` - 27 edges
6. `muted()` - 26 edges
7. `Channel` - 24 edges
8. `border()` - 22 edges
9. `system_program()` - 22 edges
10. `Profile` - 21 edges

## Surprising Connections (you probably didn't know these)
- `run()` --calls--> `networks()`  [INFERRED]
  macos/net/main_darwin.go → macos/net/config.go
- `main()` --calls--> `parse()`  [INFERRED]
  macos/net/main_darwin.go → macos/net/config.go
- `run()` --calls--> `parse()`  [INFERRED]
  macos/net/main_darwin.go → macos/net/config.go
- `TestPaths()` --calls--> `checkPaths()`  [INFERRED]
  macos/net/config_test.go → macos/net/uplink_darwin.go
- `TestRouteFields()` --calls--> `routeField()`  [INFERRED]
  macos/net/config_test.go → macos/net/uplink_darwin.go

## Import Cycles
- 2-file cycle: `src/awg.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/mac/mod.rs -> src/awg.rs`
- 4-file cycle: `src/awg.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/profiles.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`
- 5-file cycle: `src/awg.rs -> src/vpn_service.rs -> src/vpn.rs -> src/tunnel.rs -> src/mac/mod.rs -> src/awg.rs`

## Communities (68 total, 21 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (95): access_row(), access_rows_keep_compact_height_and_show_status(), Desktop, progress(), strategy_picker(), accent(), action_icon(), Appearance (+87 more)

### Community 1 - "network.rs"
Cohesion: 0.06
Nodes (26): exchange(), AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success() (+18 more)

### Community 2 - "SavedProfile"
Cohesion: 0.06
Nodes (28): mode_label(), ActiveProfile, Client, Connection, Apps, Awg, Socks, Vpn (+20 more)

### Community 3 - "ru_ranges.rs"
Cohesion: 0.07
Nodes (22): Ipv4Prefix, download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_cancellable() (+14 more)

### Community 4 - "awg.rs"
Cohesion: 0.08
Nodes (12): command(), Connected, error(), Request, serve(), Tunnel, validate(), claim() (+4 more)

### Community 5 - "updater.rs"
Cohesion: 0.12
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 6 - "SSHQuickMenu"
Cohesion: 0.07
Nodes (16): SSHList, -isFlipped, SSHNodeButton, -hitTest, SSHQuickMenu, -controlTextDidChange, -expand, -init (+8 more)

### Community 7 - "vpn.rs"
Cohesion: 0.06
Nodes (7): INVITED_VPN_COMMAND, new_adapter_id(), OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout()

### Community 8 - "menu.rs"
Cohesion: 0.07
Nodes (14): hide(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide(), ssh_menu_open(), ssh_menu_sync() (+6 more)

### Community 9 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 10 - "tools.rs"
Cohesion: 0.12
Nodes (21): best(), check(), controls(), ControlSample, diagnostic_sites(), lang(), launch(), load() (+13 more)

### Community 11 - "vless.rs"
Cohesion: 0.15
Nodes (23): BAD, configuration(), download_as(), EMPTY, encrypted_json_subscription_selects_a_group(), FETCH, imports_links_and_lists(), loopback_vless_data_transfer() (+15 more)

### Community 12 - "app_tunnel.rs"
Cohesion: 0.14
Nodes (7): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 13 - "invites.rs"
Cohesion: 0.10
Nodes (17): check_network(), configure_server(), first_setup_installs_missing_components_and_manual_update_checks_versions(), HANDLER, INVITATION_INSTALLER, INVITATIONS_MISSING, INVITATIONS_REQUIRED, Issued (+9 more)

### Community 14 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 16 - "running_apps.rs"
Cohesion: 0.16
Nodes (9): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+1 more)

### Community 18 - "testing.T"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 19 - "vless/xray.rs"
Cohesion: 0.28
Nodes (16): Node, configuration(), entry(), fields(), imports_group_without_provider_side_effects(), json_entries(), member(), merge() (+8 more)

### Community 20 - "uplink_darwin.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 21 - "Ipv4Addr"
Cohesion: 0.26
Nodes (6): adapter_label(), adapter_name_is_sanitized_before_creation(), available_name(), bypass_preserves_existing_routes_and_uses_physical_gateway(), ipv4_socket(), Routes

### Community 22 - "zapret_darwin.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 23 - "Listener"
Cohesion: 0.18
Nodes (6): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener, restore()

### Community 24 - "main.go"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 25 - "awg_import.rs"
Cohesion: 0.18
Nodes (8): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED

### Community 27 - "vpn_common.rs"
Cohesion: 0.16
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 28 - "Vpn"
Cohesion: 0.15
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 29 - "Channel"
Cohesion: 0.34
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 30 - "Latency"
Cohesion: 0.24
Nodes (9): Key, Latency, Measurement, Https, Tcp, ProbeEvent, Done, Started (+1 more)

### Community 31 - "WindowsTunnel"
Cohesion: 0.23
Nodes (6): AdapterCache, forward(), Network, Local, Service, WindowsTunnel

### Community 32 - "mac/credentials.rs"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 33 - "Log"
Cohesion: 0.22
Nodes (3): CpuTimes, Log, Trace

### Community 35 - "AccessEntry"
Cohesion: 0.19
Nodes (9): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, Imported (+1 more)

### Community 36 - "InviteUi"
Cohesion: 0.22
Nodes (5): InviteUi, Operation, Import, Manage, Share

### Community 37 - "invite_ui.rs"
Cohesion: 0.20
Nodes (7): AccessAction, Ask, Cancel, Confirm, None, last_connection_uses_moscow_time_across_day_boundaries(), moscow_time()

### Community 38 - "io"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 39 - "askpass.rs"
Cohesion: 0.20
Nodes (4): configure(), ENDPOINT, run_helper(), TOKEN

### Community 40 - ".apply"
Cohesion: 0.29
Nodes (8): add_address(), check_network(), configure_interface(), ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), ipv6_route(), ipv6_socket(), set_dns(), VPN_V6

### Community 41 - ".connect"
Cohesion: 0.22
Nodes (6): report(), run(), service_main(), service_pid(), STOP, wide()

### Community 42 - "ServiceRequest"
Cohesion: 0.22
Nodes (9): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, System (+1 more)

### Community 43 - "tools-zapret.ps1"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 44 - "redeem"
Cohesion: 0.31
Nodes (9): change_access(), generate(), issue(), openssh_accepts_bootstrap_key_in_temp_directory_with_inherited_access(), redeem(), request(), valid_public_key(), valid_user() (+1 more)

### Community 46 - "config.go"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 47 - "elevation.rs"
Cohesion: 0.28
Nodes (5): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW()

### Community 48 - "open_invitation"
Cohesion: 0.43
Nodes (6): invitation_accepts_combined_and_legacy_formats(), needs_legacy_code(), open_invitation(), open_ticket(), seal(), Ticket

### Community 50 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 51 - "AccessState"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 55 - "create_listener"
Cohesion: 0.67
Nodes (4): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status()

## Knowledge Gaps
- **43 isolated node(s):** `-isFlipped`, `-hitTest`, `-init`, `Desktop`, `Awg` (+38 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 368 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `ui.rs` to `SavedProfile`, `ru_ranges.rs`, `InviteUi`, `menu.rs`, `tools.rs`, `running_apps.rs`, `Listener`, `Latency`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `Desktop` (e.g. with `Listener` and `InviteUi`) actually correct?**
  _`Desktop` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-hitTest`, `-init` to the rest of the system?**
  _43 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05301825342725138 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `SavedProfile` to `ui.rs`, `network.rs`, `AccessEntry`, `menu.rs`, `tools.rs`, `vless.rs`, `redeem`, `invites.rs`, `Latency`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `Desktop`) actually correct?**
  _`SavedProfile` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `network.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0579476861167002 - nodes in this community are weakly interconnected._