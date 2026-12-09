# Graph Report - sshvpn-client  (2026-12-09)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 693 nodes · 1746 edges · 38 communities (26 shown, 12 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 46 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c5de3077`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ui.rs
- vpn.rs
- Client
- instance.rs
- vpn_service.rs
- running_apps.rs
- ru_ranges.rs
- app_tunnel.rs
- invites.rs
- tunnel.rs
- vpn_log.rs
- Channel
- tunnel_job.rs
- invite_ui.rs
- AccessEntry
- InviteUi
- Log
- askpass.rs
- redeem
- Tunnel
- .handle
- ServiceRequest
- open_invitation
- Tray
- create_listener
- AccessChange
- AccessState
- .new
- ProfileTab
- install-invitations.sh
- install-server.sh
- ssh-tunnel

## God Nodes (most connected - your core abstractions)
1. `Desktop` - 39 edges
2. `Client` - 34 edges
3. `SavedProfile` - 25 edges
4. `tr()` - 24 edges
5. `muted()` - 22 edges
6. `Channel` - 21 edges
7. `access_row()` - 19 edges
8. `border()` - 19 edges
9. `InviteUi` - 18 edges
10. `Tunnel` - 18 edges

## Surprising Connections (you probably didn't know these)
- `Desktop` --references--> `Listener`  [INFERRED]
  src/ui.rs → src/instance.rs
- `Desktop` --references--> `InviteUi`  [INFERRED]
  src/ui.rs → src/invite_ui.rs
- `Desktop` --references--> `Ipv4Routing`  [INFERRED]
  src/ui.rs → src/profiles.rs
- `Desktop` --references--> `SavedProfile`  [INFERRED]
  src/ui.rs → src/profiles.rs
- `Desktop` --references--> `RuRanges`  [INFERRED]
  src/ui.rs → src/ru_ranges.rs

## Import Cycles
- None detected.

## Communities (38 total, 12 thin omitted)

### Community 0 - "ui.rs"
Cohesion: 0.07
Nodes (70): access_row(), access_rows_keep_compact_height_and_show_status(), accent(), action_icon(), Appearance, Artwork, Assets, background() (+62 more)

### Community 1 - "vpn.rs"
Cohesion: 0.06
Nodes (27): ssh_error(), AdapterCache, forward(), HELLO, INVITED_VPN_COMMAND, ipv4_socket(), MULTI_HELLO, multi_vpn_rejects_addresses_outside_session_slots() (+19 more)

### Community 2 - "Client"
Cohesion: 0.08
Nodes (23): run_helper(), ActiveProfile, Client, Connection, Apps, Socks, Vpn, main() (+15 more)

### Community 3 - "instance.rs"
Cohesion: 0.05
Nodes (15): decrypt(), encrypt(), transform(), is_admin(), IsUserAnAdmin(), profile_scope(), run_as_admin(), ShellExecuteW() (+7 more)

### Community 4 - "vpn_service.rs"
Cohesion: 0.06
Nodes (10): MTU, app_requests_accept_executable_paths_but_not_arbitrary_commands(), CLIENT_ACCESS, MAX_REQUEST, PIPE, PIPE_BUFFER, POLL, SERVICE (+2 more)

### Community 5 - "running_apps.rs"
Cohesion: 0.10
Nodes (14): add_unique(), contains(), enumerate(), Picker, Process, QUERY, Row, RunningApp (+6 more)

### Community 6 - "ru_ranges.rs"
Cohesion: 0.12
Nodes (17): Ipv4Prefix, split_routes_normalize_prefixes_and_reject_invalid_cidrs(), FALLBACK_SOURCE, generated_routes_cover_exactly_the_complement(), interval(), IPV4_END, load(), load_with() (+9 more)

### Community 7 - "app_tunnel.rs"
Cohesion: 0.12
Nodes (6): AppTunnel, configuration(), configuration_routes_only_selected_executables_to_ssh(), Engine, exact_process_path(), forward_logs()

### Community 8 - "invites.rs"
Cohesion: 0.09
Nodes (16): configure_server(), first_setup_installs_missing_components_and_manual_update_checks_versions(), HANDLER, INVITATION_INSTALLER, INVITATIONS_MISSING, INVITATIONS_REQUIRED, Issued, LIST_COMMAND (+8 more)

### Community 9 - "tunnel.rs"
Cohesion: 0.17
Nodes (9): exchange(), download(), CREATE_NO_WINDOW, openssh_can_read_the_pinned_host_file_while_the_profile_is_active(), pin_host(), Profile, ssh_command(), ssh_command_policy() (+1 more)

### Community 10 - "vpn_log.rs"
Cohesion: 0.13
Nodes (3): FILE_LOCK, NEXT_SESSION, SAMPLE_INTERVAL

### Community 11 - "Channel"
Cohesion: 0.32
Nodes (5): Channel, is_ipv4_packet(), pump(), serve_apps(), serve_connection()

### Community 13 - "invite_ui.rs"
Cohesion: 0.18
Nodes (7): AccessAction, Ask, Cancel, Confirm, None, last_connection_uses_moscow_time_across_day_boundaries(), moscow_time()

### Community 14 - "AccessEntry"
Cohesion: 0.19
Nodes (9): Completion, Access, AccessChanged, Imported, Shared, last_successful_access_list_is_cached_per_server(), AccessEntry, Imported (+1 more)

### Community 15 - "InviteUi"
Cohesion: 0.22
Nodes (5): InviteUi, Operation, Import, Manage, Share

### Community 16 - "Log"
Cohesion: 0.24
Nodes (3): CpuTimes, Log, Trace

### Community 18 - "askpass.rs"
Cohesion: 0.20
Nodes (3): configure(), ENDPOINT, TOKEN

### Community 19 - "redeem"
Cohesion: 0.27
Nodes (9): change_access(), generate(), issue(), openssh_accepts_bootstrap_key_in_temp_directory_with_inherited_access(), redeem(), request(), valid_public_key(), valid_user() (+1 more)

### Community 21 - ".handle"
Cohesion: 0.25
Nodes (4): authorized_session(), console_process(), report(), service_main()

### Community 22 - "ServiceRequest"
Cohesion: 0.28
Nodes (7): Request, request(), service_rejects_invalid_addresses_routes_and_extra_fields(), service_round_trips_a_profile_and_validates_routes(), ServiceRequest, Apps, System

### Community 23 - "open_invitation"
Cohesion: 0.43
Nodes (6): invitation_accepts_combined_and_legacy_formats(), needs_legacy_code(), open_invitation(), open_ticket(), seal(), Ticket

### Community 24 - "Tray"
Cohesion: 0.33
Nodes (3): Action, Quit, Tray

### Community 25 - "create_listener"
Cohesion: 0.33
Nodes (7): create_listener(), listener(), listener_acl(), named_pipe_transfers_config_and_cleanup_status(), run(), service_pid(), wide()

### Community 26 - "AccessChange"
Cohesion: 0.40
Nodes (5): AccessChange, RemoveExpired, RemoveRevoked, Restore, Revoke

### Community 27 - "AccessState"
Cohesion: 0.40
Nodes (5): AccessState, Active, Expired, Pending, Revoked

### Community 29 - "ProfileTab"
Cohesion: 0.50
Nodes (4): ProfileTab, Connection, Routing, Users

## Knowledge Gaps
- **30 isolated node(s):** `Check`, `ConfiguringAdapter`, `Ready`, `Cancel`, `Confirm` (+25 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 212 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Desktop` connect `ui.rs` to `Client`, `instance.rs`, `running_apps.rs`, `ru_ranges.rs`, `invites.rs`, `InviteUi`, `Tray`, `ProfileTab`?**
  _High betweenness centrality (0.094) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `Desktop` (e.g. with `Listener` and `InviteUi`) actually correct?**
  _`Desktop` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Check`, `ConfiguringAdapter`, `Ready` to the rest of the system?**
  _30 weakly-connected nodes found - possible missing edges._
- **Should `ui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07031567538273946 - nodes in this community are weakly interconnected._
- **Why does `Client` connect `Client` to `ui.rs`, `vpn.rs`, `invite_ui.rs`?**
  _High betweenness centrality (0.081) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `tr()` (e.g. with `access_row()` and `.show()`) actually correct?**
  _`tr()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `vpn.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05712050078247261 - nodes in this community are weakly interconnected._