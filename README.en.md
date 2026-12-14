<img src="assets/ssh-tunnel-logo.png" width="72" height="72" alt="SSH Tunnel">

# SSH Tunnel

[Русский](README.md) · **English**

SSH Tunnel is a client for Windows x64 and Apple Silicon Macs (experimental) for connecting to your own SSH server, importing an AmneziaWG configuration, or choosing a node from a VLESS subscription. Each profile has its own routing settings. The interface is available in English and Russian.

[Project website](https://sshvpn-connect.github.io/sshvpn-client/en/) · [Download for Windows x64](https://github.com/SSHVPN-Connect/sshvpn-client/releases/latest/download/ssh-tunnel-setup-x64.exe) · [macOS for Apple Silicon (experimental)](https://github.com/SSHVPN-Connect/sshvpn-client/releases/download/v5.1.2/ssh-tunnel-macos-arm64.pkg) · [Release notes](https://github.com/SSHVPN-Connect/sshvpn-client/releases/latest)

## User guide

[Step-by-step instructions for connections, invitations and routing](docs/guide.en.md)

## Choose a connection

| Mode | Use it to | What you need |
| --- | --- | --- |
| SSH (VPN) | Route IPv4 traffic for the computer or selected networks through your server | An SSH server with SSH Tunnel components or an invitation from its owner |
| SOCKS5 | Connect a proxy-aware app such as a browser through a local proxy | An SSH server with TCP forwarding enabled or an invitation |
| AmneziaWG (AWG) | Connect using an existing configuration | A `.conf` file, configuration text, or a `vpn://` link containing a single ready-to-use AWG configuration |
| VLESS | Connect to one node or switch between nodes in a subscription | A `vless://` link or an HTTPS subscription URL containing VLESS nodes |

## Profiles

You can expand several profile groups in the sidebar. A crown marks profiles that can manage a server. Browsing another profile keeps your current connection active. Connecting to a new profile disconnects the previous one and displays a notification.

On Windows, closing the window minimizes the client to the system tray. Choose **Exit** from the tray menu to disconnect and quit. The client checks for updates at startup and keeps profiles across upgrades.

## VLESS subscriptions

On Windows and macOS, you can import an XHTTP `vless://` link or an HTTPS subscription with compatible Xray JSON groups. For automatic selection groups, the client checks multiple servers. A **TCP** label means that only the server port responded. A latency value without the TCP label indicates a successful HTTPS request through the tunnel.

Refresh a subscription to get its current node list. The latency test sends an HTTPS request through each node and measures how long the test endpoint takes to respond through that configuration. Double-click a node to connect.

## Routing

- **All IPv4 traffic** sends IPv4 traffic through the VPN while respecting more specific system routes. AWG uses the networks in `AllowedIPs` by default.
- **CIDR list** selects addresses and networks such as `192.0.2.0/24`. In AWG, this list can only narrow the scope of `AllowedIPs`.
- **Per-app routing** in SSH (VPN) for Windows sends new TCP connections from selected apps through SSH and blocks intercepted UDP traffic. Existing connections and system DNS requests may still use the regular network.
- **Bypass Russian IPs** keeps Russian IP ranges outside the tunnel. The client refreshes the list automatically and warns about overlapping routes. A large routing table can increase connection time.

## SSH servers and invitations

Automatic SSH (VPN) setup requires Debian or Ubuntu, access to `/dev/net/tun` and package repositories, and SSH on port 22. When you save a new `root` profile, the client installs missing server components and enables IPv4 forwarding. For existing profiles, open **Users → Update server** when the button is available.

Owners can use **Share** to grant access without sharing their server password. Each invitation expires after 30 minutes and can be redeemed once. The recipient pastes the entire code into the invitation field when creating a profile. Owners can check invitation status, see the last sign-in, and revoke access.

## Other tools

**[Zapret](https://github.com/Flowseal/zapret-discord-youtube)** is an optional component installed from the client. It runs independently of the VPN. You can select a strategy, check for updates, enable automatic startup or game mode, and remove the component. Changes require Windows administrator approval.

The strategy test compares Discord API and YouTube HTTPS responses with control measurements taken before and after the test with Zapret off. If both endpoints already respond, the client skips the recommendation. An active VPN or router settings may affect the results.

**[RKN Block Checker](https://github.com/MayersScott/rkn-block-checker)** checks your current network, a list of websites, or a TCP port on a server. Enter an IP address or select a server you manage. Running diagnostics from that server requires an owner SSH profile and Python 3.10 or later on the server.

## macOS

**macOS support is experimental.** SSH Tunnel supports Apple Silicon Macs running macOS 13 or later. VLESS requires macOS 26 or later.

Testing on an Apple Silicon Mac confirmed HTTPS access over AWG and VLESS and verified that ZapretMac resumed after disconnecting.

The **22** menu bar icon shows the active profile and server. Expand a subscription to search its servers or switch to a recent connection. The client supports XHTTP and compatible JSON auto-selection groups. A **TCP** label means that the server port responded but the HTTPS check through the tunnel did not succeed.

The [macOS client](macos/README.md) includes a system network service and stores the profile encryption key in Keychain. The package lacks a Developer ID Installer signature and Apple notarization.

## Roadmap

- [ ] Self-hosted AmneziaWG (AWG) deployment
- [ ] Self-hosted VLESS deployment
- [ ] Integration with awg-router

### Next phase

- [ ] Android app
- [ ] iOS app
