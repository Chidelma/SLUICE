using System;
using System.Threading.Tasks;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;
using Windows.Storage.Pickers;
using WinRT.Interop;

namespace Sluice;

public sealed class AddFolderDialog
{
    private const double FieldWidth = 360;
    private readonly SyncModel model;
    private readonly Window owner;
    private readonly ContentDialog dialog;
    private readonly TextBlock folderText = new() { Text = SluiceText.NoFolder, TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center };
    private readonly TextBox name = Field(SluiceText.Name, string.Empty);
    private readonly TextBox endpoint = Field(SluiceText.Endpoint, SluiceText.EndpointHint);
    private readonly TextBox region = Field(SluiceText.Region, string.Empty);
    private readonly TextBox bucket = Field(SluiceText.Bucket, string.Empty);
    private readonly TextBox prefix = Field(SluiceText.Prefix, string.Empty);
    private readonly TextBox keyId = Field(SluiceText.KeyId, string.Empty);
    private readonly PasswordBox secret = new() { Header = SluiceText.Secret, Width = FieldWidth };
    private readonly TextBlock status = new() { TextWrapping = TextWrapping.Wrap };
    private string folder = string.Empty;

    public AddFolderDialog(SyncModel model, XamlRoot root, Window owner)
    {
        this.model = model;
        this.owner = owner;
        region.Text = SluiceText.DefaultRegion;
        dialog = new ContentDialog
        {
            Title = SluiceText.AddFolderTitle,
            Content = new ScrollViewer { Content = Fields() },
            PrimaryButtonText = SluiceText.Add,
            SecondaryButtonText = SluiceText.TestConnection,
            CloseButtonText = SluiceText.Cancel,
            DefaultButton = ContentDialogButton.Primary,
            XamlRoot = root,
        };
        dialog.PrimaryButtonClick += OnAddClicked;
        dialog.SecondaryButtonClick += OnTestClicked;
        Connect();
        Update();
    }

    public async Task ShowAsync() => await dialog.ShowAsync();

    private static TextBox Field(string header, string hint) => new() { Header = header, PlaceholderText = hint, Width = FieldWidth };

    private StackPanel Fields()
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(FolderRow());
        foreach (var element in new UIElement[] { name, endpoint, region, bucket, prefix, keyId, secret })
        {
            panel.Children.Add(element);
        }
        panel.Children.Add(new TextBlock { Text = SluiceText.SecretNote, TextWrapping = TextWrapping.Wrap, Style = (Style)Application.Current.Resources["CaptionTextBlockStyle"] });
        panel.Children.Add(status);
        return panel;
    }

    private StackPanel FolderRow()
    {
        var choose = new Button { Content = SluiceText.Choose };
        choose.Click += async (_, _) => await ChooseFolder();
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        row.Children.Add(new TextBlock { Text = SluiceText.Folder, VerticalAlignment = VerticalAlignment.Center });
        row.Children.Add(choose);
        row.Children.Add(folderText);
        return row;
    }

    private void Connect()
    {
        foreach (var box in new[] { name, endpoint, region, bucket, prefix, keyId })
        {
            box.TextChanged += (_, _) => Update();
        }
        secret.PasswordChanged += (_, _) => Update();
    }

    private PairForm Form() =>
        new(name.Text.Trim(), folder, endpoint.Text.Trim(), region.Text.Trim(), bucket.Text.Trim(), prefix.Text.Trim(), keyId.Text.Trim(), secret.Password);

    private void Update()
    {
        var problem = model.FormProblem(Form());
        status.Text = problem ?? string.Empty;
        SetReady(problem is null);
    }

    private void SetReady(bool ready)
    {
        dialog.IsPrimaryButtonEnabled = ready;
        dialog.IsSecondaryButtonEnabled = ready;
    }

    private async Task ChooseFolder()
    {
        var picker = new FolderPicker();
        picker.FileTypeFilter.Add("*");
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(owner));
        var chosen = await picker.PickSingleFolderAsync();
        TakeFolder(chosen?.Path, chosen?.Name);
    }

    private void TakeFolder(string? path, string? folderName)
    {
        if (path is null)
        {
            return;
        }
        folder = path;
        folderText.Text = path;
        name.Text = name.Text.Trim().Length == 0 ? folderName ?? string.Empty : name.Text;
        Update();
    }

    private async void OnTestClicked(ContentDialog sender, ContentDialogButtonClickEventArgs args)
    {
        args.Cancel = true;
        ShowStep(FormStep.Working);
        ShowStep(await model.TestConnectionAsync(Form()));
    }

    private async void OnAddClicked(ContentDialog sender, ContentDialogButtonClickEventArgs args)
    {
        args.Cancel = true;
        ShowStep(FormStep.Working);
        var step = await model.AddAsync(Form());
        ShowStep(step);
        CloseWhenAdded(step);
    }

    private void ShowStep(FormStep step)
    {
        status.Text = step.Kind == FormStepKind.Added ? string.Empty : step.Text;
        SetReady(step.Kind != FormStepKind.Working);
    }

    private void CloseWhenAdded(FormStep step)
    {
        if (step.Kind == FormStepKind.Added)
        {
            dialog.Hide();
        }
    }
}
