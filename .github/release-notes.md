### Install

| Download | Install and start | Requirements |
|---|---|---|
| `macos-universal.pkg` | Open the package and follow the installer, then open **Sluice** from **Applications** | macOS 15 or later, Apple silicon or Intel |
| `win-x64.zip` or `win-arm64.zip` | Extract the whole archive and open `Sluice.exe` | Windows 10 version 2004 or later, or Windows 11 |
| `linux-x64.deb` or `linux-arm64.deb` | `sudo apt install ./<file>.deb`, then start **Sluice** from your app menu | Debian 13, Ubuntu 24.04 or later, with GTK 4.10+ |
| `linux-x64.tar.gz` or `linux-arm64.tar.gz` | Extract with `tar -xzf` and run `./sluice` | glibc 2.39+ and GTK 4.10+ |

Check your download with `SHA256SUMS.txt`. The packages are not signed yet. On macOS, if the package "can't be opened", choose **Open Anyway** in **System Settings → Privacy & Security**. On Windows, if SmartScreen warns, choose **More info → Run anyway**.

Sluice keeps secret keys in the system's secret store: Keychain on macOS, Credential Manager on Windows, and the Secret Service (GNOME Keyring or KWallet) on Linux.
