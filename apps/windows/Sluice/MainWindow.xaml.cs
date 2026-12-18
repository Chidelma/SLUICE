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
    private const int PopupMargin = 12;
    private readonly SyncModel? model;
    private readonly ReopenGuard reopenGuard = new(TimeProvider.System);
    private readonly OverlappedPresenter presenter = OverlappedPresenter.Create();
    private readonly FocusWatch focusWatch;
    private readonly UpdateActions? updates;
    private bool pinned;
    private IReadOnlyList<PairView> shown = [];
    private readonly Dictionary<string, PairRow> rows = [];
    private readonly List<string> rowIds = [];

    public MainWindow(SyncModel? model, string failure, UpdateModel? updateModel)
    {
        this.model = model;
        InitializeComponent();
        updates = ActionsFor(updateModel);
        focusWatch = new FocusWatch(HideAfterLeaving);
        ConfigurePresenter();
        ResizeForDisplay();
        AppWindow.IsShownInSwitchers = false;
        AppWindow.Closing += HideInsteadOfClosing;
        AppWindow.SetIcon(AppIcons.AppIcon);
        WriteLabels();
        ShowFailure(failure);
        Refresh();
    }

    public UpdateActions? Updates => updates;

    public OverallView Overall => model?.Overall ?? new OverallView(OverallKind.NeedsAttention, SluiceText.CannotStart);

    public void Refresh()
    {
        model?.Refresh();
        Headline.Text = Overall.Headline;
        ShowPairs(model?.Pairs ?? []);
        ShowMessage(model?.Message);
        ShowUpdate(updates?.Step ?? UpdateStep.Idle);
    }

    public System.Threading.Tasks.Task ClickUpdate() => updates?.ClickAsync() ?? System.Threading.Tasks.Task.CompletedTask;

    public void ShowWindow()
    {
        PlaceNearTaskbar();
        AppWindow.Show();
        Activate();
        ForegroundWindow.Bring(this);
        focusWatch.Start();
    }

    public void Toggle() => ShowOrHide(ShouldHide());

    public void UseAsNormalWindow()
    {
        pinned = true;
        AppWindow.Closing -= HideInsteadOfClosing;
        AppWindow.IsShownInSwitchers = true;
        presenter.IsAlwaysOnTop = false;
        presenter.IsMinimizable = true;
        presenter.SetBorderAndTitleBar(true, true);
    }

    private bool ShouldHide() => AppWindow.IsVisible || !reopenGuard.AllowsShow();

    private void ShowOrHide(bool hide)
    {
        if (hide)
        {
            focusWatch.Stop();
            AppWindow.Hide();
            return;
        }
        ShowWindow();
    }

    private void HideAfterLeaving()
    {
        if (pinned)
        {
            return;
        }
        AppWindow.Hide();
        reopenGuard.NoteHidden();
    }

    private void ConfigurePresenter()
    {
        presenter.IsResizable = false;
        presenter.IsMaximizable = false;
        presenter.IsMinimizable = false;
        presenter.IsAlwaysOnTop = true;
        presenter.SetBorderAndTitleBar(true, false);
        AppWindow.SetPresenter(presenter);
    }

    private void PlaceNearTaskbar()
    {
        var display = DisplayArea.Primary;
        var margin = (int)(PopupMargin * WindowDpi.ScaleOf(this));
        var window = new ScreenArea(0, 0, AppWindow.Size.Width, AppWindow.Size.Height);
        var point = PopupPlacement.NearTaskbar(AreaOf(display.OuterBounds), AreaOf(display.WorkArea), window, margin);
        AppWindow.Move(new PointInt32(point.X, point.Y));
    }

    private static ScreenArea AreaOf(RectInt32 rect) => new(rect.X, rect.Y, rect.Width, rect.Height);

    private void ResizeForDisplay()
    {
        var scale = WindowDpi.ScaleOf(this);
        var workArea = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var height = Math.Min((int)(Height * scale), workArea.Height - (int)(ScreenMargin * scale));
        AppWindow.Resize(new SizeInt32((int)(Width * scale), height));
    }

    private void WriteLabels()
    {
        AddButton.Content = SluiceText.AddDrive;
        EmptyAddButton.Content = SluiceText.AddDrive;
        ToolTipService.SetToolTip(SyncAllButton, SluiceText.SyncAll);
        ToolTipService.SetToolTip(MoreButton, SluiceText.More);
        UpdateItem.Text = SluiceText.CheckForUpdates;
        UpdateItem.Visibility = updates is null ? Visibility.Collapsed : Visibility.Visible;
        LoginItem.Text = SluiceText.LaunchAtLogin;
        LoginItem.IsChecked = RunKeyLoginItem.IsEnabled();
        QuitItem.Text = SluiceText.Quit;
        EmptyTitle.Text = SluiceText.EmptyTitle;
        EmptyDetail.Text = SluiceText.EmptyDetail;
        AddButton.IsEnabled = model is not null;
        SyncAllButton.IsEnabled = model is not null;
    }

    private UpdateActions? ActionsFor(UpdateModel? updateModel) =>
        updateModel is null ? null : new UpdateActions(updateModel, WindowsUpdateInstaller.InstallAsync, ShowUpdateMessage, () => AppExit.Quit(model));

    private void ShowUpdateMessage(string message)
    {
        Banner.Message = message;
        Banner.IsOpen = true;
    }

    private void ShowUpdate(UpdateStep step)
    {
        UpdateButton.Visibility = step.ShowsUpdate ? Visibility.Visible : Visibility.Collapsed;
        UpdateButton.Content = step.Text;
        UpdateButton.IsEnabled = step.CanInstall;
        UpdateItem.Text = step.MenuText;
        UpdateItem.IsEnabled = !step.IsBusy;
    }

    private async void OnUpdateClicked(object sender, RoutedEventArgs args) => await ClickUpdate();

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
