# Graph Report - sshvpn-client  (2026-12-13)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1259 nodes · 3106 edges · 64 communities (43 shown, 21 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 182 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2872d7ef`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- SavedProfile
- app_tunnel.rs
- SSHQuickMenu
- invite_ui.rs
- vpn.rs
- updater.rs
- network.rs
- menu.rs
- vpn_service.rs
- awg_import.rs
- ru_ranges.rs
- invites.rs
- vpn_log.rs
- tools.rs
- vless.rs
- xray.rs
- with
- Ipv4Addr
- .start
- service.c
- testing.T
- tunnel.rs
- uplink_darwin.go
- zapret_darwin.go
- main.go
- instance.rs
- instant
- Listener
- Latency
- Vpn
- Channel
- mac/credentials.rs
- Profile
- Bridge
- duration
- io
- .connect
- ServiceRequest
- tools-zapret.ps1
- config.go
- elevation.rs
- change_access
- system_program
- Node
- uplinkBind
- authorized_session
- create_listener
- install-invitations.sh
- install-server.sh
- Ipv6Addr
- package.sh
- sign-update.sh
- ssh-tunnel
- sshvpn.local/net

## God Nodes (most connected - your core abstractions)
1. `Desktop` - 50 edges
2. `SavedProfile` - 37 edges
3. `Client` - 36 edges
4. `tr()` - 34 edges
5. `SSHQuickMenu` - 29 edges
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

## Communities (64 total, 21 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.05
Nodes (96): access_row(), access_rows_keep_compact_height_and_show_status(), Desktop, lang(), outcome(), progress(), strategy_picker(), accent() (+88 more)

### Community 1 - "SavedProfile"
Cohesion: 0.06
Nodes (29): run_helper(), mode_label(), ActiveProfile, Client, Connection, Apps, Awg, Socks (+21 more)

### Community 2 - "app_tunnel.rs"
Cohesion: 0.05
Nodes (19): AppTunnel, cancellation_before_first_poll_never_starts_ssh(), configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs(), command() (+11 more)

### Community 3 - "SSHQuickMenu"
Cohesion: 0.06
Nodes (26): SSHList, -isFlipped, SSHMenuBackground, -drawRect, SSHMenuButton, -acceptsFirstMouse, -hitTest, SSHMenuPanel (+18 more)

### Community 4 - "invite_ui.rs"
Cohesion: 0.06
Nodes (26): AccessAction, Ask, Cancel, Confirm, None, Completion, Access, AccessChanged (+18 more)

### Community 5 - "vpn.rs"
Cohesion: 0.05
Nodes (9): INVITED_VPN_COMMAND, ipv6_guard_uses_the_same_keys_for_setup_and_cleanup(), OWNER_VPN_COMMAND, powershell(), powershell_runs_multiline_scripts_and_reports_utf8_errors(), powershell_stops_at_deadline(), powershell_timeout(), read_packets() (+1 more)

### Community 6 - "updater.rs"
Cohesion: 0.12
Nodes (29): API, Asset, ASSET, check(), corrupted_data_never_completes(), download(), example(), Failure (+21 more)

### Community 7 - "network.rs"
Cohesion: 0.09
Nodes (15): AdapterCache, authorize(), disconnect(), engine(), err(), exchange(), incomplete_ack_is_not_success(), Managed (+7 more)

### Community 8 - "menu.rs"
Cohesion: 0.07
Nodes (15): hide(), node_id(), ordered_nodes(), recent_nodes_keep_original_indices_after_refresh(), remember(), ssh_menu_hide(), ssh_menu_open(), ssh_menu_sync() (+7 more)

### Community 9 - "vpn_service.rs"
Cohesion: 0.06
Nodes (9): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+1 more)

### Community 10 - "awg_import.rs"
Cohesion: 0.08
Nodes (17): decode(), imports_amnezia_and_preserves_endpoint(), INVALID, link(), MAX_JSON, rejects_bad_links_and_ambiguous_profiles(), unpack(), UNSUPPORTED (+9 more)

### Community 11 - "ru_ranges.rs"
Cohesion: 0.11
Nodes (20): Ipv4Prefix, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), download(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load() (+12 more)

### Community 12 - "invites.rs"
Cohesion: 0.10
Nodes (22): check_network(), configure_server(), first_setup_installs_missing_components_and_manual_update_checks_versions(), HANDLER, invitation_accepts_combined_and_legacy_formats(), INVITATION_INSTALLER, INVITATIONS_MISSING, INVITATIONS_REQUIRED (+14 more)

### Community 13 - "vpn_log.rs"
Cohesion: 0.10
Nodes (6): CpuTimes, FILE_LOCK, Log, NEXT_SESSION, SAMPLE_INTERVAL, Trace

### Community 14 - "tools.rs"
Cohesion: 0.14
Nodes (19): best(), check(), controls(), ControlSample, diagnostic_sites(), launch(), load(), rank_strategies() (+11 more)

### Community 15 - "vless.rs"
Cohesion: 0.16
Nodes (21): setup_server(), configuration(), download_as(), EMPTY, encrypted_json_subscription_selects_a_group(), FETCH, imports_links_and_lists(), loopback_vless_data_transfer() (+13 more)

### Community 16 - "xray.rs"
Cohesion: 0.13
Nodes (15): configure(), ENDPOINT, TOKEN, BAD, UNSUP, auto_group_skips_dead_members_and_respects_stop(), fields(), member() (+7 more)

### Community 17 - "with"
Cohesion: 0.09
Nodes (21): RUSTUP_TOOLCHAIN, jobs, macos, runs-on, steps, timeout-minutes, name, on (+13 more)

### Community 18 - "Ipv4Addr"
Cohesion: 0.25
Nodes (9): add_address(), bypass_preserves_existing_routes_and_uses_physical_gateway(), check_network(), configure_interface(), ipv4_socket(), ipv6_route(), ipv6_socket(), Routes (+1 more)

### Community 20 - ".start"
Cohesion: 0.16
Nodes (9): adapter_label(), adapter_name_is_sanitized_before_creation(), AdapterCache, available_name(), forward(), Network, Local, Service (+1 more)

### Community 22 - "testing.T"
Cohesion: 0.15
Nodes (12): networks(), parse(), TestAWG3(), TestHandshakeState(), TestPaths(), TestProfile(), TestRouteFields(), hasHandshake() (+4 more)

### Community 23 - "tunnel.rs"
Cohesion: 0.16
Nodes (3): CREATE_NO_WINDOW, owns_socks_listener(), Tunnel

### Community 24 - "uplink_darwin.go"
Cohesion: 0.25
Nodes (11): run(), session(), vless(), vlessConfig(), waitForStop(), checkPaths(), configureDNS(), routeField() (+3 more)

### Community 25 - "zapret_darwin.go"
Cohesion: 0.18
Nodes (11): main(), guardZapret(), isZapJob(), launchctl(), pauseZapret(), systemControl(), TestZapDetection(), TestZapLifecycle() (+3 more)

### Community 26 - "main.go"
Cohesion: 0.17
Nodes (7): configure(), main(), parse(), physical(), run(), TestLocalPair(), request

### Community 28 - "instant"
Cohesion: 0.16
Nodes (7): cancelled_download_worker_stops_its_child(), bounded_output(), HELLO, MULTI_HELLO, read_greeting(), multi_vpn_rejects_addresses_outside_session_slots(), vpn_rejects_the_retired_server_install_request()

### Community 29 - "Listener"
Cohesion: 0.19
Nodes (5): create_event(), create_event_with_descriptor(), installer_can_request_shutdown_and_the_instance_can_be_reclaimed(), Instance, Listener

### Community 30 - "Latency"
Cohesion: 0.22
Nodes (10): Key, Latency, Measurement, Https, Tcp, probe_id(), ProbeEvent, Done (+2 more)

### Community 31 - "Vpn"
Cohesion: 0.16
Nodes (6): Status, ConfiguringAdapter, Ready, Vpn, wait_for_greeting(), wait_for_ssh_exit()

### Community 32 - "Channel"
Cohesion: 0.34
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 33 - "mac/credentials.rs"
Cohesion: 0.27
Nodes (6): cipher(), decrypt(), encrypt(), SecKeychainAddGenericPassword(), SecKeychainFindGenericPassword(), SecKeychainItemFreeContent()

### Community 34 - "Profile"
Cohesion: 0.35
Nodes (7): exchange(), openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), pin_host(), Profile, ssh_command(), ssh_command_policy(), ssh_error()

### Community 35 - "Bridge"
Cohesion: 0.24
Nodes (4): Bridge, configuration(), https(), initial_member()

### Community 37 - "io"
Cohesion: 0.22
Nodes (3): decrypt(), encrypt(), transform()

### Community 38 - ".connect"
Cohesion: 0.22
Nodes (6): report(), run(), service_main(), service_pid(), STOP, wide()

### Community 39 - "ServiceRequest"
Cohesion: 0.22
Nodes (9): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, Awg, System (+1 more)

### Community 40 - "tools-zapret.ps1"
Cohesion: 0.27
Nodes (6): Measure-Control(), Measure-Web(), Read-Strategy(), Report-Step(), Save-JsonFile(), Set-Strategy()

### Community 42 - "config.go"
Cohesion: 0.25
Nodes (3): TestXrayBridge(), localBridge, request

### Community 43 - "elevation.rs"
Cohesion: 0.28
Nodes (5): is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW()

### Community 44 - "change_access"
Cohesion: 0.25
Nodes (7): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke, change_access(), valid_user()

### Community 45 - "system_program"
Cohesion: 0.43
Nodes (8): generate(), issue(), openssh_accepts_bootstrap_key_in_temp_directory_with_inherited_access(), redeem(), request(), valid_public_key(), write_bootstrap_key(), system_program()

### Community 46 - "Node"
Cohesion: 0.50
Nodes (8): Node, unpack(), entry(), imports_group_without_provider_side_effects(), json_entries(), probe(), unpack(), xhttp()

### Community 49 - "create_listener"
Cohesion: 0.67
Nodes (4): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status()

## Knowledge Gaps
- **46 isolated node(s):** `-isFlipped`, `-acceptsFirstMouse`, `-hitTest`, `-canBecomeKeyWindow`, `-canBecomeMainWindow` (+41 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 373 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `ui.rs` to `SavedProfile`, `invite_ui.rs`, `menu.rs`, `awg_import.rs`, `ru_ranges.rs`, `tools.rs`, `vless.rs`, `Listener`, `Latency`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `Desktop` (e.g. with `Listener` and `InviteUi`) actually correct?**
  _`Desktop` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `-isFlipped`, `-acceptsFirstMouse`, `-hitTest` to the rest of the system?**
  _46 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.051697699890470974 - nodes in this community are weakly interconnected._
- **Why does `SavedProfile` connect `SavedProfile` to `ui.rs`, `Profile`, `invite_ui.rs`, `menu.rs`, `invites.rs`, `system_program`, `change_access`, `vless.rs`, `tools.rs`, `Latency`?**
  _High betweenness centrality (0.055) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `SavedProfile` (e.g. with `Subscription` and `Desktop`) actually correct?**
  _`SavedProfile` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `SavedProfile` be split into smaller, more focused modules?**
  _Cohesion score 0.05868544600938967 - nodes in this community are weakly interconnected._