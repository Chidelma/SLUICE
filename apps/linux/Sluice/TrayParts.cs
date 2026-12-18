using Avalonia.Controls.ApplicationLifetimes;
using Sluice.Kit;

namespace Sluice;

public sealed record TrayParts(MainWindow Window, SyncModel Model, IClassicDesktopStyleApplicationLifetime Desktop);
