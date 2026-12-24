# SSH Tunnel user guide

[← Back to the README](../README.en.md) · [Русский](guide.md) · **English**

## Getting started

[Download SSH Tunnel for Windows x64](https://github.com/SSHVPN-Connect/sshvpn-client/releases/latest/download/ssh-tunnel-setup-x64.exe). The [experimental Apple Silicon package](https://github.com/SSHVPN-Connect/sshvpn-client/releases/download/v5.1.2/ssh-tunnel-macos-arm64.pkg) is distributed separately. [More about macOS](../macos/README.md).

On Windows 5.2.4, the first screen offers two ways to get started.

- **Import profile** detects an SSH Tunnel invitation, a VLESS link, an HTTPS subscription or an AWG configuration. Paste the text or open a `.conf` file, then choose **Continue**.
- **My server** takes one SSH login. Enter the profile name, host and credentials, then choose **Add server**. A root login sets up missing SSH Tunnel components and checks Docker for AWG and VLESS. Other accounts save SSH only.

If exactly one supported AWG container is running, the client registers a device such as `Admin 22SSH (Windows 11)` on the server. It also imports a single running VLESS container managed by SSH Tunnel. Both connections stay in the same profile. If several containers qualify for one protocol, open that protocol’s tab to choose one. Missing AWG and VLESS services are not installed automatically.

For additional profiles, use **New profile** in the sidebar.

| What you have | Choose | What you get |
| --- | --- | --- |
| A code starting with `ssh-tunnel-invite-1:` | [By invitation](#activate) | SSH (VPN) or SOCKS5 without the owner's password |
| An SSH server address and a password or private key | [SSH](#ssh) | An IPv4 VPN or a local [SOCKS5 proxy](#socks) |
| A `.conf` file, configuration text or a `vpn://` link | [AWG](#awg) | An AmneziaWG tunnel |
| A `vless://` link or an HTTPS subscription URL | [VLESS](#vless) | A single server or a list of servers to choose from |

**Server owners** — [Create an invitation](#share) · [Review or revoke access](#manage)

**Settings** — [Routing](#routing) · [Diagnostics and updates](#help)

Once you save a profile, select it in the sidebar and turn on the switch at the top. Wait for **Connected** or **Tunnel active**. Viewing another profile keeps your connection active. Turning on a different profile switches the connection to it.

<a id="activate"></a>
## Connect with an invitation

1. Open **New profile → By invitation**.
2. Paste the entire string into **Invitation code**, including the `ssh-tunnel-invite-1:` prefix and the final part after the colon. Current invitations need only this one string.
3. Click **Activate**. When the profile name appears, click **Save profile** (the button may read **Сохранить профиль**).
4. Select the saved profile. Choose **SSH (VPN)** for your computer or **SOCKS5** for an individual app, then turn on the switch.

Each code can be activated once within **30 minutes**. After activation, reconnect using the saved profile. Ask for a new invitation for each additional device. If a legacy invitation prompts for a separate **Decryption code**, ask the owner for it.

<a id="ssh"></a>
## Connect to your own SSH server

Automatic VPN setup requires a Debian or Ubuntu server with SSH on port 22, access to `/dev/net/tun` and access to package repositories. Use `root` only on a server you administer.

1. Choose **New profile → SSH**. Enter a profile name, SSH address and username. For example, use `Home`, `vpn.example.org` and `root`.
2. Choose a sign-in method. Enter your SSH password or select a **private key** file such as `id_ed25519`. The `.pub` file contains the public key. If your private key is encrypted, enter its passphrase.
3. Click **Save**. When you save a new `root` profile, the client installs missing server components and enables IPv4 forwarding. Wait for setup to finish.
4. Choose **SSH (VPN)** and turn on the connection. To send only selected networks through the server, [configure routing](#routing) first.

For an existing profile, open **Users**. If **Update server** appears, click it and wait for setup to finish.

<a id="socks"></a>
## Set up SOCKS5 for one app

1. Select an SSH profile or a profile created from an invitation. Switch to **SOCKS5**. The server must allow TCP forwarding.
2. Connect and check the local address displayed in SSH Tunnel. The default is `127.0.0.1:1080`.
3. Open the other app's proxy settings. Choose **SOCKS5**, enter `127.0.0.1` as the host and use port `1080` or the port shown in your profile.
4. Test the connection in that app. Other apps continue using their usual connection. After disconnecting the profile, disable the proxy in the app to restore direct access.

<a id="share"></a>
## Create an invitation

1. Select an SSH profile that signs in as `root`. A crown marks profiles that can manage the server.
2. Click the **Share** icon in the top bar or open **Users → Issued invitations → Add**.
3. Optionally enter a **Recipient name** such as `Anna — laptop` so you can identify the entry later. Click **Create invitation**.
4. Click **Copy** and send the code privately to the recipient along with the [activation instructions](#activate).

> Anyone who has the unused code can redeem it. Keep invitation codes, server passwords and private keys private. If someone else received the code, revoke access and issue a new invitation.

<a id="manage"></a>
## Review or revoke access

Select the owner's profile, open **Users** and click the refresh icon next to **Issued invitations**. Check the recipient, status and last connection time.

| Status | What to do |
| --- | --- |
| Awaiting activation | The code is still unused. Click **Revoke** to cancel it. |
| Activated | The recipient has redeemed the code. To end access, click **Revoke** and confirm. |
| Expired | Create a new invitation. You can delete the expired entry. |
| Access revoked | You can delete the entry. Issue a new invitation to grant access again. |

Deleting the local profile from the recipient's computer does not revoke server access. Manage access from the owner's profile.

<a id="awg"></a>
## Import AmneziaWG

1. Choose **New profile → AWG**.
2. Click **Open .conf** or paste the configuration text or a `vpn://` link. Use one complete AWG configuration with a single `[Peer]` section.
3. Enter a profile name, click **Save** and connect.

The configuration's `AllowedIPs` defines which networks can use the tunnel. You can narrow that list under **Routing**. Protect the file like a password because it contains a private key.

<a id="vless"></a>
## Add VLESS, XHTTP or an Xray subscription

1. Open **New profile → VLESS**.
2. Paste a single `vless://` link or an HTTPS subscription URL. Use the same field for XHTTP. The client selects the engine automatically. Subscriptions can include compatible Xray JSON groups.
3. Click **Save**. For a single link, turn on the profile. For a subscription, open **Connection** and double-click a server to connect.
4. Choose a **Subscription node** on the home screen. **Ping all** tests only the selected subscription. To fetch changes from the provider, disconnect the profile and click **Refresh subscription**.

If your provider sends an announcement, it appears above the node table when you import or refresh the subscription. Hover over a shortened message to read it in full. Click **Ping** to sort the table, click a row to select a node, or double-click to connect.

| Result | Meaning |
| --- | --- |
| `≈100 ms` | Estimated ping for a successful 330 ms HTTPS request. The client divides the duration by 3.3. Hover over the node in the list to see the full duration. |
| No reply | The check failed. Refresh the subscription and try another server. |

For automatic selection groups, the client checks multiple servers. A successful test of one address does not guarantee every site will work. Keep subscription URLs private because they may contain personal access tokens.

<a id="routing"></a>
## Choose which traffic uses the VPN

Disconnect the profile you want to change, open **Routing**, choose a mode and click **Save**. Reconnect to apply the changes. Each profile has its own routing settings.

- **All IPv4 traffic** sends IPv4 connections through the VPN, subject to exclusions and more specific system routes. This mode does not cover IPv6.
- **CIDR list** sends selected networks through the VPN. Use `/32` for a single IPv4 address, such as `192.0.2.10/32`. A network might look like `192.0.2.0/24`. Replace these examples with your own addresses.
- **Per app** is available for SSH (VPN) on Windows. Select the `.exe` files, save the list and restart those apps. New TCP connections use SSH. Intercepted UDP traffic is blocked. System DNS requests may still go directly.
- **Bypass Russian IPs** excludes Russian IPv4 ranges. If an added network overlaps an exclusion, remove the overlap or turn off the bypass. Large route lists may increase connection time.

<a id="help"></a>
## Diagnostics and updates

| Problem | What to try |
| --- | --- |
| The Users tab is missing | Select the owner's original SSH profile with the `root` username. Profiles created from invitations do not have this tab. |
| Activation fails | Check that you copied the whole code and it has not been used. If more than 30 minutes have passed, request a new invitation. |
| You need to check the network | On Windows, open **Other → RKN Block Checker**. Check the network, specific sites or a server's TCP port. The port check does not verify SSH credentials. |
| You want to test Zapret | On Windows, open **Other → Zapret**. Install it separately in the app. It operates independently of the VPN. Disconnect the VPN before comparing strategies. The checks cover Discord and YouTube HTTPS endpoints. They do not test calls or video playback. |
| Customize Zapret | Open **Edit strategy**. Set repeats to 0 to use the original values. In **My domains**, enter one domain per line without the protocol or path. Use Punycode for international names. Remove any domains listed under both Include and Exclude. Saving restarts Zapret if it is running. |
| An update won't install | Save any edits, disconnect the VPN and click **Check for updates**. If an installer was replaced under the same version number, download it manually from the [release page](https://github.com/SSHVPN-Connect/sshvpn-client/releases/latest). |

On Windows, closing the window minimizes SSH Tunnel to the system tray. Choose **Exit** (**Выйти**) from the tray menu to disconnect and quit. On a Mac, use the **22** menu bar icon to manage the connection while the window is closed.
