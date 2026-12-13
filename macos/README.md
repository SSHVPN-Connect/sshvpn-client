# SSH Tunnel for macOS

**Experimental support for Apple Silicon.** SSH Tunnel runs on macOS 13 or later. VLESS requires macOS 26 or later. The [5.1.2 installer](https://github.com/SSHVPN-Connect/sshvpn-client/releases/download/v5.1.2/ssh-tunnel-macos-arm64.pkg) is not signed with a Developer ID Installer certificate or notarized by Apple.

## Connections

Testing on an Apple Silicon Mac confirmed HTTPS access over AWG and VLESS and verified that ZapretMac resumed after disconnecting.

SSH Tunnel supports SSH VPN, local SOCKS5, single-peer IPv4 AmneziaWG profiles and VLESS. Each profile can route IPv4 traffic through the tunnel or limit it to selected networks. Per-app routing is available on Windows only.

The **22** menu bar icon shows the active connection. The menu groups profiles by protocol, expands VLESS subscriptions and lists recently connected servers first. Closing the main window keeps the tunnel running.

## VLESS subscriptions

The client supports VLESS links, XHTTP and compatible Xray JSON groups. It uses VLESS servers from the subscription and manages its own routing rules. A subscription refresh can request both the standard and Happ-compatible formats from the same provider.

Latency checks measure the time to an HTTPS response through a server. For auto-selection groups, the client checks members in batches. **TCP** indicates that a direct connection to the server port succeeded while the HTTPS check failed. It does not confirm that the tunnel works.

## System integration

The installer registers an on-demand system service for VPN routes and DNS. Connecting and switching profiles use this service without repeating the administrator prompt. macOS Keychain protects the profile encryption key and may request access separately.

If ZapretMac is running, SSH Tunnel temporarily pauses it system-wide during a VPN session, including split routing, and attempts to restore it on disconnect. SOCKS5 leaves ZapretMac running.

The updater checks the package size, SHA-256 digest and project signature before opening the macOS installer.
