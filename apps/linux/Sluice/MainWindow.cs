using System;
using System.Collections.Generic;
using System.Linq;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Input;
using Avalonia.Layout;
using Avalonia.Media;
using Avalonia.Threading;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class MainWindow : Window
{
    private const double WindowWidth = 460;
    private const double WindowHeight = 620;
    private const double Edge = 16;
    private static readonly TimeSpan FocusSettle = TimeSpan.FromMilliseconds(150);
    private readonly SyncModel? model;
    private readonly IClassicDesktopStyleApplicationLifetime desktop;
    private readonly ReopenGuard reopenGuard = new(TimeProvider.System);
    private readonly TextBlock headline = FormRows.Note(string.Empty);
    private readonly StackPanel pairList = new() { Spacing = AppStyle.SmallSpacing };
    private readonly ScrollViewer listScroller = new();
    private readonly StackPanel emptyState;
    private readonly MessageBanner banner;
    private readonly MenuItem updateItem = new() { Header = SluiceText.CheckForUpdates };
    private readonly UpdateRow updateRow;
    private readonly UpdateActions? updates;
    private readonly MenuItem loginItem = new() { Header = SluiceText.OpenAtLogin, ToggleType = MenuItemToggleType.CheckBox };
    private readonly Dictionary<string, PairRow> rows = [];
    private readonly List<string> rowIds = [];
    private IReadOnlyList<PairView>? shown;
    private bool pinned;

    public MainWindow(SyncModel? model, string failure, IClassicDesktopStyleApplicationLifetime desktop, UpdateModel? updateModel)
    {
        this.model = model;
        this.desktop = desktop;
        banner = new MessageBanner(() => model?.DismissMessage());
        updates = ActionsFor(updateModel);
        updateRow = new UpdateRow(ClickUpdate);
        emptyState = EmptyState.Make(OpenAddDrive, model is not null);
        Title = SluiceText.AppName;
        Icon = AppIcons.AppIcon;
        Width = WindowWidth;
        Height = WindowHeight;
        Content = Assemble();
        Closing += OnClosing;
        KeyDown += OnKeyDown;
        Deactivated += (_, _) => DispatcherTimer.RunOnce(HideAfterLeaving, FocusSettle);
        ShowFailure(failure);
        Refresh();
    }

    public UpdateActions? Updates => updates;

    public OverallView Overall => model?.Overall ?? new OverallView(OverallKind.NeedsAttention, SluiceText.CannotStart);

    public void Refresh()
    {
        model?.Refresh();
        headline.Text = Overall.Headline;
        ShowPairs(model?.Pairs ?? []);
        ShowMessage(model?.Message);
        ShowUpdate(updates?.Step ?? UpdateStep.Idle);
    }

    public System.Threading.Tasks.Task ClickUpdate() => updates?.ClickAsync() ?? System.Threading.Tasks.Task.CompletedTask;

    public void ShowWindow()
    {
        Show();
        Activate();
    }

    public void Toggle() => ShowOrHide(ShouldHide());

    public void ShowAtStart(bool withoutTray) => KeepOpenWhen(withoutTray);

    private bool ShouldHide() => new[] { IsVisible, !reopenGuard.AllowsShow() }.Contains(true);

    private void ShowOrHide(bool hide)
    {
        if (hide)
        {
            Hide();
            return;
        }
        ShowWindow();
    }

    private void KeepOpenWhen(bool withoutTray)
    {
        if (withoutTray)
        {
            pinned = true;
            Console.Error.WriteLine(SluiceText.NoTray);
            ShowWindow();
        }
    }

    private void HideAfterLeaving()
    {
        if (new[] { pinned, !IsVisible, IsActive, OwnedWindows.Count > 0 }.Contains(true))
        {
            return;
        }
        Hide();
        reopenGuard.NoteHidden();
    }

    private void OnKeyDown(object? sender, KeyEventArgs args) => QuitWhen(args.KeyModifiers == KeyModifiers.Control && args.Key == Key.Q);

    private void QuitWhen(bool quitKeys)
    {
        if (quitKeys)
        {
            AppExit.Quit(model, desktop);
        }
    }

    private void OnClosing(object? sender, WindowClosingEventArgs args) => CloseOrHide(args, ClosedByUser(args));

    private bool ClosedByUser(WindowClosingEventArgs args) => args.CloseReason == WindowCloseReason.WindowClosing;

    private void CloseOrHide(WindowClosingEventArgs args, bool byUser)
    {
        if (!byUser)
        {
            return;
        }
        args.Cancel = true;
        HideOrQuit();
    }

    private void HideOrQuit()
    {
        if (pinned)
        {
            AppExit.Quit(model, desktop);
            return;
        }
        Hide();
    }

    private Grid Assemble()
    {
        var root = new Grid { RowDefinitions = new RowDefinitions("Auto,Auto,Auto,*"), RowSpacing = AppStyle.Spacing, Margin = new Thickness(Edge) };
        root.Children.Add(Header());
        Grid.SetRow(banner.Root, 1);
        root.Children.Add(banner.Root);
        Grid.SetRow(updateRow.Root, 2);
        root.Children.Add(updateRow.Root);
        listScroller.Content = pairList;
        Grid.SetRow(listScroller, 3);
        Grid.SetRow(emptyState, 3);
        root.Children.Add(listScroller);
        root.Children.Add(emptyState);
        return root;
    }

    private Grid Header()
    {
        var header = new Grid { ColumnDefinitions = new ColumnDefinitions("*,Auto,Auto,Auto"), ColumnSpacing = AppStyle.SmallSpacing };
        var titles = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        titles.Children.Add(new TextBlock { Text = SluiceText.AppName, FontSize = AppStyle.TitleSize, FontWeight = FontWeight.SemiBold });
        titles.Children.Add(headline);
        header.Children.Add(titles);
        AddToHeader(header, AddButton(), 1);
        AddToHeader(header, SyncAllButton(), 2);
        AddToHeader(header, MoreButton(), 3);
        return header;
    }

    private static void AddToHeader(Grid header, Control control, int column)
    {
        Grid.SetColumn(control, column);
        header.Children.Add(control);
    }

    private Button AddButton()
    {
        var button = new Button { Content = SluiceText.AddDrive, IsEnabled = model is not null, VerticalAlignment = VerticalAlignment.Center, Classes = { "accent" } };
        button.Click += (_, _) => OpenAddDrive();
        return button;
    }

    private Button SyncAllButton()
    {
        var button = IconButton(Icons.Sync, SluiceText.SyncAll);
        button.IsEnabled = model is not null;
        button.Click += (_, _) => SyncAll();
        return button;
    }

    private Button MoreButton()
    {
        var button = IconButton(Icons.More, SluiceText.More);
        var quit = new MenuItem { Header = SluiceText.Quit };
        quit.Click += (_, _) => AppExit.Quit(model, desktop);
        loginItem.IsChecked = AutostartEntry.ForUser().IsEnabled();
        loginItem.Click += (_, _) => ToggleLogin();
        updateItem.IsVisible = updates is not null;
        updateItem.Click += async (_, _) => await ClickUpdate();
        button.Flyout = new MenuFlyout { Items = { updateItem, loginItem, new Separator(), quit } };
        return button;
    }

    private static Button IconButton(string path, string tip)
    {
        var button = new Button { Content = Icons.Make(path, AppStyle.ButtonIconSize), VerticalAlignment = VerticalAlignment.Center };
        ToolTip.SetTip(button, tip);
        Avalonia.Automation.AutomationProperties.SetName(button, tip);
        return button;
    }

    private void ToggleLogin()
    {
        var entry = AutostartEntry.ForUser();
        entry.SetEnabled(loginItem.IsChecked);
        loginItem.IsChecked = entry.IsEnabled();
    }

    private void SyncAll()
    {
        model?.SyncAll();
        Refresh();
    }

    private async void OpenAddDrive()
    {
        await new AddDriveDialog(model!).ShowAsync(this);
        Refresh();
    }

    private UpdateActions? ActionsFor(UpdateModel? updateModel) =>
        updateModel is null ? null : new UpdateActions(updateModel, UpdateInstaller.InstallAsync, banner.Show, () => AppExit.Quit(model, desktop));

    private void ShowUpdate(UpdateStep step)
    {
        updateRow.Show(step);
        updateItem.Header = step.MenuText;
        updateItem.IsEnabled = !step.IsBusy;
    }

    private void ShowFailure(string failure)
    {
        if (failure.Length > 0)
        {
            banner.ShowFixed(SluiceText.CannotStart, failure);
        }
    }

    private void ShowMessage(string? message)
    {
        if (message is not null)
        {
            banner.Show(message);
        }
    }

    private void ShowPairs(IReadOnlyList<PairView> pairs)
    {
        if (shown is not null && pairs.SequenceEqual(shown, PairViewComparer.Instance))
        {
            return;
        }
        shown = pairs;
        emptyState.IsVisible = pairs.Count == 0;
        listScroller.IsVisible = pairs.Count > 0;
        ShowRows(pairs, pairs.Select(pair => pair.Id).SequenceEqual(rowIds));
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
        pairList.Children.Clear();
        foreach (var pair in pairs)
        {
            var row = new PairRow(pair, new PairActions(this, model!));
            rows.Add(pair.Id, row);
            rowIds.Add(pair.Id);
            pairList.Children.Add(row.Root);
        }
    }
}
