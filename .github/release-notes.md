### Install

Sluice is a web server, `sluice-server`. Build it from source as the README's **Building** section says, then open the web page it prints. Packages that install it as a service on macOS, Windows and Linux come in a later release.

The server keeps bucket secret keys in the system's secret store: Keychain on macOS, Credential Manager on Windows, and the Secret Service (GNOME Keyring or KWallet) on Linux.
