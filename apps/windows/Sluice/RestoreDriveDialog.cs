using System;
using System.Threading.Tasks;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class RestoreDriveDialog
{
    private const double FieldWidth = 360;
    private readonly SyncModel model;
    private readonly PairView pair;
    private readonly ContentDialog dialog;
    private readonly DrivePicker drives = new(FieldWidth);
    private readonly TextBlock status = new() { TextWrapping = TextWrapping.Wrap, Width = FieldWidth };

    public RestoreDriveDialog(SyncModel model, PairView pair, XamlRoot root)
    {
        this.model = model;
        this.pair = pair;
        dialog = new ContentDialog
        {
            Title = SluiceText.RestoreTitle,
            Content = Fields(),
            PrimaryButtonText = SluiceText.Restore,
            CloseButtonText = SluiceText.Cancel,
            DefaultButton = ContentDialogButton.Primary,
            XamlRoot = root,
        };
        dialog.PrimaryButtonClick += OnRestoreClicked;
        drives.Changed += Update;
        drives.Refresh();
    }

    public async Task ShowAsync() => await dialog.ShowAsync();

    private StackPanel Fields()
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(Text(SluiceText.RestoreDetail(pair.Name, pair.RemoteText)));
        panel.Children.Add(drives.Row());
        panel.Children.Add(Text(SluiceText.RestoreNote));
        panel.Children.Add(status);
        return panel;
    }

    private static TextBlock Text(string text) => new() { Text = text, TextWrapping = TextWrapping.Wrap, Width = FieldWidth };

    private void Update() => dialog.IsPrimaryButtonEnabled = drives.Chosen is not null;

    private void OnRestoreClicked(ContentDialog sender, ContentDialogButtonClickEventArgs args)
    {
        var problem = model.Restore(pair.Id, drives.ChosenPath);
        status.Text = problem ?? string.Empty;
        args.Cancel = problem is not null;
    }
}
