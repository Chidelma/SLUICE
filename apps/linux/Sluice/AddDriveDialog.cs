using System.Threading.Tasks;
using Avalonia.Controls;
using Avalonia.Media;
using Sluice.Bridge;
using Sluice.Kit;

namespace Sluice;

public sealed class AddDriveDialog
{
    private const char SecretMask = '•';
    private readonly SyncModel model;
    private readonly Window dialog;
    private readonly DrivePicker drives = new();
    private readonly TextBox name = FormRows.Field(string.Empty);
    private readonly TextBox endpoint = FormRows.Field(SluiceText.EndpointHint);
    private readonly TextBox region = FormRows.Field(string.Empty);
    private readonly TextBox bucket = FormRows.Field(string.Empty);
    private readonly TextBox keyId = FormRows.Field(string.Empty);
    private readonly TextBox secret = new() { PasswordChar = SecretMask };
    private readonly TextBlock status = new() { TextWrapping = TextWrapping.Wrap };
    private readonly Button add = DialogWindow.Button(SluiceText.Add, true);
    private readonly Button test = DialogWindow.Button(SluiceText.TestConnection, false);
    private readonly Button cancel = DialogWindow.Button(SluiceText.Cancel, false);

    public AddDriveDialog(SyncModel model)
    {
        this.model = model;
        region.Text = SluiceText.DefaultRegion;
        dialog = DialogWindow.Make(SluiceText.AddDriveTitle, Fields(), cancel, test, add);
        Connect();
        drives.Refresh();
    }

    public Task ShowAsync(Window owner) => dialog.ShowDialog(owner);

    private StackPanel Fields()
    {
        var panel = new StackPanel { Spacing = AppStyle.Spacing };
        panel.Children.Add(drives.Row());
        panel.Children.Add(FormRows.Labeled(SluiceText.Name, name));
        panel.Children.Add(FormRows.Labeled(SluiceText.Endpoint, endpoint));
        panel.Children.Add(FormRows.Labeled(SluiceText.Region, region));
        panel.Children.Add(FormRows.Labeled(SluiceText.Bucket, bucket));
        panel.Children.Add(FormRows.Note(SluiceText.WholeBucketNote));
        panel.Children.Add(FormRows.Labeled(SluiceText.KeyId, keyId));
        panel.Children.Add(FormRows.Labeled(SluiceText.Secret, secret));
        panel.Children.Add(FormRows.Note(SluiceText.KeyringNote));
        panel.Children.Add(status);
        return panel;
    }

    private void Connect()
    {
        drives.Changed += () => TakeDrive(drives.Chosen);
        foreach (var box in new[] { name, endpoint, region, bucket, keyId, secret })
        {
            box.TextChanged += (_, _) => Update();
        }
        cancel.Click += (_, _) => dialog.Close();
        test.Click += async (_, _) => await TestAsync();
        add.Click += async (_, _) => await AddAsync();
    }

    private PairForm Form() =>
        new(Trimmed(name), drives.ChosenPath, Trimmed(endpoint), Trimmed(region), Trimmed(bucket), Trimmed(keyId), secret.Text ?? string.Empty);

    private static string Trimmed(TextBox box) => (box.Text ?? string.Empty).Trim();

    private void Update()
    {
        var problem = model.FormProblem(Form());
        status.Text = problem ?? string.Empty;
        SetReady(problem is null);
    }

    private void SetReady(bool ready)
    {
        add.IsEnabled = ready;
        test.IsEnabled = ready;
    }

    private void TakeDrive(ExternalDrive? drive)
    {
        if (drive is null)
        {
            Update();
            return;
        }
        name.Text = Trimmed(name).Length == 0 ? drive.Name : name.Text;
        Update();
    }

    private async Task TestAsync()
    {
        ShowStep(FormStep.Working);
        ShowStep(await model.TestConnectionAsync(Form()));
    }

    private async Task AddAsync()
    {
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
            dialog.Close();
        }
    }
}
