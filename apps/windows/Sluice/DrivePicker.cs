using System.Linq;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Kit;

namespace Sluice;

public sealed class DrivePicker
{
    private readonly ComboBox drives;
    private readonly Button refresh = new() { Content = SluiceText.Refresh, VerticalAlignment = VerticalAlignment.Bottom };

    public DrivePicker(double width)
    {
        drives = new ComboBox { Header = SluiceText.Drive, Width = width, PlaceholderText = SluiceText.NoDrive };
        refresh.Click += (_, _) => Refresh();
    }

    public event System.Action? Changed;

    public ExternalDrive? Chosen => drives.SelectedItem as ExternalDrive;

    public string ChosenPath => Chosen?.Path ?? string.Empty;

    public StackPanel Row()
    {
        drives.SelectionChanged += (_, _) => Changed?.Invoke();
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        row.Children.Add(drives);
        row.Children.Add(refresh);
        return row;
    }

    public void Refresh()
    {
        var chosen = ChosenPath;
        var connected = DriveList.Current();
        drives.ItemsSource = connected;
        drives.SelectedItem = connected.FirstOrDefault(drive => drive.Path == chosen);
        Changed?.Invoke();
    }
}
