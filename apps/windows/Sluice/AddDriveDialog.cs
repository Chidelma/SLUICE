using System;
using System.Linq;
using System.Threading.Tasks;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class AddDriveDialog
{
    private const double FieldWidth = 360;
    private readonly SyncModel model;
    private readonly ContentDialog dialog;
    private readonly ComboBox drives = new() { Header = SluiceText.Drive, Width = FieldWidth, PlaceholderText = SluiceText.NoDrive };
    private readonly TextBox name = Field(SluiceText.Name, string.Empty);
    private readonly TextBox endpoint = Field(SluiceText.Endpoint, SluiceText.EndpointHint);
    private readonly TextBox region = Field(SluiceText.Region, string.Empty);
    private readonly TextBox bucket = Field(SluiceText.Bucket, string.Empty);
    private readonly TextBox keyId = Field(SluiceText.KeyId, string.Empty);
    private readonly PasswordBox secret = new() { Header = SluiceText.Secret, Width = FieldWidth };
    private readonly TextBlock status = new() { TextWrapping = TextWrapping.Wrap };

    public AddDriveDialog(SyncModel model, XamlRoot root)
    {
        this.model = model;
        region.Text = SluiceText.DefaultRegion;
        dialog = new ContentDialog
        {
            Title = SluiceText.AddDriveTitle,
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
        RefreshDrives();
    }

    public async Task ShowAsync() => await dialog.ShowAsync();

    private static TextBox Field(string header, string hint) => new() { Header = header, PlaceholderText = hint, Width = FieldWidth };

    private StackPanel Fields()
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(DriveRow());
        foreach (var element in new UIElement[] { name, endpoint, region, bucket, Note(SluiceText.WholeBucketNote), keyId, secret })
        {
            panel.Children.Add(element);
        }
        panel.Children.Add(Note(SluiceText.SecretNote));
        panel.Children.Add(status);
        return panel;
    }

    private static TextBlock Note(string text) =>
        new() { Text = text, TextWrapping = TextWrapping.Wrap, Width = FieldWidth, Style = (Style)Application.Current.Resources["CaptionTextBlockStyle"] };

    private StackPanel DriveRow()
    {
        var refresh = new Button { Content = SluiceText.Refresh, VerticalAlignment = VerticalAlignment.Bottom };
        refresh.Click += (_, _) => RefreshDrives();
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10 };
        row.Children.Add(drives);
        row.Children.Add(refresh);
        return row;
    }

    private void Connect()
    {
        drives.SelectionChanged += (_, _) => TakeDrive(drives.SelectedItem as ExternalDrive);
        foreach (var box in new[] { name, endpoint, region, bucket, keyId })
        {
            box.TextChanged += (_, _) => Update();
        }
        secret.PasswordChanged += (_, _) => Update();
    }

    private PairForm Form() =>
        new(name.Text.Trim(), ChosenPath(), endpoint.Text.Trim(), region.Text.Trim(), bucket.Text.Trim(), keyId.Text.Trim(), secret.Password);

    private string ChosenPath() => (drives.SelectedItem as ExternalDrive)?.Path ?? string.Empty;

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

    private void RefreshDrives()
    {
        var chosen = ChosenPath();
        var connected = DriveList.Current();
        drives.ItemsSource = connected;
        drives.SelectedItem = connected.FirstOrDefault(drive => drive.Path == chosen);
        Update();
    }

    private void TakeDrive(ExternalDrive? drive)
    {
        if (drive is null)
        {
            Update();
            return;
        }
        name.Text = name.Text.Trim().Length == 0 ? drive.Name : name.Text;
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
