using System;
using System.Collections.Generic;
using System.Linq;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;
using Sluice.Utils;
using Windows.Graphics;

namespace Sluice;

public sealed partial class MainWindow : Window
{
    private const int Width = 460;
    private const int Height = 620;
    private const int ScreenMargin = 48;
    private readonly SyncModel? model;
    private IReadOnlyList<PairView> shown = [];
    private readonly Dictionary<string, PairRow> rows = [];
    private readonly List<string> rowIds = [];

    public MainWindow(SyncModel? model, string failure)
    {
        this.model = model;
        InitializeComponent();
        ResizeForDisplay();
        AppWindow.Closing += HideInsteadOfClosing;
        AppWindow.SetIcon(AppIcons.AppIcon);
        WriteLabels();
        ShowFailure(failure);
        Refresh();
    }

    public OverallView Overall => model?.Overall ?? new OverallView(OverallKind.NeedsAttention, SluiceText.CannotStart);

    public void Refresh()
    {
        model?.Refresh();
        Headline.Text = Overall.Headline;
        ShowPairs(model?.Pairs ?? []);
        ShowMessage(model?.Message);
    }

    public void ShowWindow()
    {
        AppWindow.Show();
        Activate();
    }

    private void ResizeForDisplay()
    {
        var scale = WindowDpi.ScaleOf(this);
        var workArea = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var height = Math.Min((int)(Height * scale), workArea.Height - (int)(ScreenMargin * scale));
        AppWindow.Resize(new SizeInt32((int)(Width * scale), height));
    }

    public void UseAsNormalWindow() => AppWindow.Closing -= HideInsteadOfClosing;

    private void WriteLabels()
    {
        AddButton.Content = SluiceText.AddDrive;
        EmptyAddButton.Content = SluiceText.AddDrive;
        ToolTipService.SetToolTip(SyncAllButton, SluiceText.SyncAll);
        ToolTipService.SetToolTip(MoreButton, SluiceText.More);
        LoginItem.Text = SluiceText.LaunchAtLogin;
        LoginItem.IsChecked = RunKeyLoginItem.IsEnabled();
        QuitItem.Text = SluiceText.Quit;
        EmptyTitle.Text = SluiceText.EmptyTitle;
        EmptyDetail.Text = SluiceText.EmptyDetail;
        AddButton.IsEnabled = model is not null;
        SyncAllButton.IsEnabled = model is not null;
    }

    private void ShowFailure(string failure)
    {
        if (failure.Length == 0)
        {
            return;
        }
        Banner.Title = SluiceText.CannotStart;
        Banner.Message = failure;
        Banner.IsClosable = false;
        Banner.IsOpen = true;
    }

    private void ShowMessage(string? message)
    {
        if (message is null)
        {
            return;
        }
        Banner.Message = message;
        Banner.IsOpen = true;
    }

    private void ShowPairs(IReadOnlyList<PairView> pairs)
    {
        if (pairs.SequenceEqual(shown, PairViewComparer.Instance))
        {
            return;
        }
        shown = pairs;
        EmptyState.Visibility = pairs.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
        ListScroller.Visibility = pairs.Count == 0 ? Visibility.Collapsed : Visibility.Visible;
        var sameDrives = pairs.Select(pair => pair.Id).SequenceEqual(rowIds);
        ShowRows(pairs, sameDrives);
    }

    private void ShowRows(IReadOnlyList<PairView> pairs, bool sameDrives)
    {
        if (sameDrives)
        {
            UpdateRows(pairs);
            return;
        }
        RebuildRows(pairs);
    }

    private void UpdateRows(IReadOnlyList<PairView> pairs)
    {
        foreach (var pair in pairs)
        {
            rows[pair.Id].Update(pair);
        }
    }

    private void RebuildRows(IReadOnlyList<PairView> pairs)
    {
        rows.Clear();
        rowIds.Clear();
        PairList.Children.Clear();
        foreach (var pair in pairs)
        {
            var row = new PairRow(pair, new PairActions(this, model!));
            rows.Add(pair.Id, row);
            rowIds.Add(pair.Id);
            PairList.Children.Add(row.Root);
        }
    }

    private static void HideInsteadOfClosing(AppWindow sender, AppWindowClosingEventArgs args)
    {
        args.Cancel = true;
        sender.Hide();
    }

    private async void OnAddClicked(object sender, RoutedEventArgs args)
    {
        await new AddDriveDialog(model!, Content.XamlRoot).ShowAsync();
        Refresh();
    }

    private void OnSyncAllClicked(object sender, RoutedEventArgs args)
    {
        model?.SyncAll();
        Refresh();
    }

    private void OnLoginClicked(object sender, RoutedEventArgs args)
    {
        RunKeyLoginItem.SetEnabled(LoginItem.IsChecked);
        LoginItem.IsChecked = RunKeyLoginItem.IsEnabled();
    }

    private void OnQuitClicked(object sender, RoutedEventArgs args) => AppExit.Quit(model);

    private void OnBannerClosed(InfoBar sender, InfoBarClosedEventArgs args) => model?.DismissMessage();
}
