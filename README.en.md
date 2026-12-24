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
| AmneziaWG (AWG) | Deploy a server or import a profile | Root SSH access for setup, a `.conf` file, configuration text, or a `vpn://` link |
| VLESS | Connect to one node or switch between nodes in a subscription | A `vless://` link or an HTTPS subscription URL containing VLESS nodes |

## Profiles

On first launch in Windows 5.2.4, choose **Import profile** for an invitation, link, subscription or AWG file. Choose **My server** to enter SSH credentials once. With root access, the client checks existing AWG and VLESS services and groups compatible connections under one profile.

You can expand several profile groups in the sidebar. A crown marks profiles that can manage a server. Browsing another profile keeps your current connection active. Connecting to a new profile disconnects the previous one and displays a notification.

On Windows, closing the window minimizes the client to the system tray. Choose **Exit** from the tray menu to disconnect and quit. The client checks for updates at startup and keeps profiles across upgrades.

## Self-hosted VLESS

Open **New profile → Self-hosted → VLESS**. Enter a profile name, a Linux server address and root SSH credentials (password or key). Python 3 and Docker are required. On systems with apt and systemd the app can install docker.io. Allow inbound TCP traffic on the selected port (443 by default) in your firewall and hosting provider settings.

| Transport | Required settings |
|---|---|
| TCP + REALITY + Vision, XHTTP + REALITY, gRPC + REALITY | A separate domain serving TLS 1.3 and HTTP/2 on port 443, reachable from the server. |
| XHTTP + TLS, WebSocket + TLS, HTTPUpgrade + TLS | A valid certificate domain, OpenSSL and existing `fullchain.pem` and `privkey.pem` files in `/etc/letsencrypt/live/<domain>/`. Manage issuance and renewal separately. |

Choose **Set up VLESS**. The app creates an Xray container and saves a connection profile without the root password. Each port has one access identity. Repeating setup with the same port, transport and domain returns the same credentials. Choose another free port for a different configuration.

The container is named `ssh-tunnel-vless-<port>`. The directory `/var/lib/ssh-tunnel-vless/<port>/` contains secrets. Removing the local profile leaves the server container and access active.

## VLESS subscriptions

Choose **Create profile → Subscription → Paste**, then click **Add subscription**. Use the HTTPS URL from your provider, including a URL issued for Happ. Leave the name blank to use the subscription title or the provider’s domain. Select a node and connect once the list loads. Keep the URL private because it grants access to the subscription.

On Windows and macOS, you can import an XHTTP `vless://` link or an HTTPS subscription with compatible Xray JSON groups. For automatic selection groups, the client checks multiple servers.

Select a node or click **Refresh subscription** on the home screen. **Ping all** checks only the current subscription. The client sends an HTTPS GET through each node to `https://cp.cloudflare.com/generate_204`. For HTTP 204 responses, it divides the request time by 3.3 and marks the estimated ping with ≈. Hover over a node in the list to see the full duration. Failed checks show “No reply”.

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

Use **Edit strategy** to toggle individual rules, change repeat counts or restore the defaults. **My domains** lets you manage shared inclusion and exclusion lists across strategies. Zapret updates preserve your settings.

The strategy test compares Discord API and YouTube HTTPS responses with control measurements taken before and after the test with Zapret off. If both endpoints already respond, the client skips the recommendation. An active VPN or router settings may affect the results.

**[RKN Block Checker](https://github.com/MayersScott/rkn-block-checker)** checks your current network, a list of websites, or a TCP port on a server. Enter an IP address or select a server you manage. Running diagnostics from that server requires an owner SSH profile and Python 3.10 or later on the server.

## macOS

**macOS support is experimental.** SSH Tunnel supports Apple Silicon Macs running macOS 13 or later. VLESS requires macOS 26 or later.

Testing on an Apple Silicon Mac confirmed HTTPS access over AWG and VLESS and verified that ZapretMac resumed after disconnecting.

The **22** menu bar icon shows the active profile and server. Expand a subscription to search its servers or switch to a recent connection. The client supports XHTTP and compatible JSON auto-selection groups.

The [macOS client](macos/README.md) includes a system network service and stores the profile encryption key in Keychain. The package lacks a Developer ID Installer signature and Apple notarization.

## Self-hosted AmneziaWG

Choose **New profile → Self-hosted → AWG**, enter a device name, Linux server address and root SSH credentials (port 22), then select **Set up AWG**. The server needs Python 3, Docker and `/dev/net/tun`. On apt-based systems with systemd the wizard can install `docker.io`. Allow the UDP port shown in the AWG endpoint through any cloud firewall.

The wizard saves an SSH owner profile and an AWG device profile. Use **Users → Manage** in the device profile or **Connection → AmneziaWG → Manage** in the owner profile to create, rename or revoke peers. The client supports running `amnezia-awg2` and `amnezia-awg` containers. When both are running, select one in the AWG tab.

To regenerate a configuration, click the key icon in the user row and confirm. The name and IP stay the same. The old configuration stops working. Copy the new `.conf` from the same row and send it to the device owner over a secure channel.

Create one profile per device. **Copy .conf** includes the private key, so share it only with its recipient. Deleting a local profile and revoking server access are separate actions.

## Roadmap

- [x] Self-hosted AmneziaWG (AWG) deployment
- [ ] Self-hosted VLESS deployment
- [ ] Integration with awg-router

### Next phase

- [ ] Android app
- [ ] iOS app
