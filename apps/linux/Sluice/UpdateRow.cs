using System;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Layout;
using Sluice.Kit;

namespace Sluice;

public sealed class UpdateRow
{
    private readonly Button button = new() { HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Center, Classes = { "accent" } };
    private readonly Border root;

    public UpdateRow(Func<System.Threading.Tasks.Task> click)
    {
        button.Click += async (_, _) => await click();
        root = new Border { Child = button, IsVisible = false, CornerRadius = new CornerRadius(AppStyle.Corner) };
    }

    public Control Root => root;

    public void Show(UpdateStep step)
    {
        root.IsVisible = step.ShowsUpdate;
        button.Content = step.Text;
        button.IsEnabled = step.CanInstall;
    }
}
