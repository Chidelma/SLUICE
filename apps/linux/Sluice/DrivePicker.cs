using System;
using System.Linq;
using Avalonia.Controls;
using Avalonia.Layout;
using Sluice.Kit;

namespace Sluice;

public sealed class DrivePicker
{
    private readonly ComboBox drives = new() { PlaceholderText = SluiceText.NoDrive, HorizontalAlignment = HorizontalAlignment.Stretch };
    private readonly Button refresh = new() { Content = SluiceText.Refresh };

    public DrivePicker()
    {
        refresh.Click += (_, _) => Refresh();
        drives.SelectionChanged += (_, _) => Changed?.Invoke();
    }

    public event Action? Changed;

    public ExternalDrive? Chosen => drives.SelectedItem as ExternalDrive;

    public string ChosenPath => Chosen?.Path ?? string.Empty;

    public StackPanel Row()
    {
        var row = new Grid { ColumnDefinitions = new ColumnDefinitions("*,Auto"), ColumnSpacing = AppStyle.SmallSpacing };
        Grid.SetColumn(refresh, 1);
        row.Children.Add(drives);
        row.Children.Add(refresh);
        return FormRows.Labeled(SluiceText.Drive, row);
    }

    public void Refresh()
    {
        var chosen = ChosenPath;
        var connected = LinuxDriveList.Current();
        drives.ItemsSource = connected;
        drives.SelectedItem = connected.FirstOrDefault(drive => drive.Path == chosen);
        Changed?.Invoke();
    }
}
