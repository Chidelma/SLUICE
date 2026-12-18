using System.Linq;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Kit;

namespace Sluice;

public sealed class DrivePicker
{
    private const double Spacing = 10;
    private readonly double width;
    private readonly ComboBox drives = new() { Header = SluiceText.Drive, PlaceholderText = SluiceText.NoDrive, HorizontalAlignment = HorizontalAlignment.Stretch };
    private readonly Button refresh = new() { Content = SluiceText.Refresh, VerticalAlignment = VerticalAlignment.Bottom };

    public DrivePicker(double width)
    {
        this.width = width;
        refresh.Click += (_, _) => Refresh();
    }

    public event System.Action? Changed;

    public ExternalDrive? Chosen => drives.SelectedItem as ExternalDrive;

    public string ChosenPath => Chosen?.Path ?? string.Empty;

    public Grid Row()
    {
        drives.SelectionChanged += (_, _) => Changed?.Invoke();
        var row = new Grid { Width = width, ColumnSpacing = Spacing };
        row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        Grid.SetColumn(refresh, 1);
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
