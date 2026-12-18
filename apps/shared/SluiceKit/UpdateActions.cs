using System;
using System.Threading.Tasks;

namespace Sluice.Kit;

public sealed class UpdateActions(UpdateModel model, Func<string, Task<string?>> install, Action<string> showMessage, Action quit)
{
    public UpdateStep Step => model.Step;

    public Task CheckWhenDueAsync() => model.CheckWhenDueAsync();

    public Task ClickAsync() => InstallOrCheck(model.Step.CanInstall);

    private Task InstallOrCheck(bool canInstall)
    {
        if (canInstall)
        {
            return InstallAsync();
        }
        return CheckAsync();
    }

    private async Task CheckAsync()
    {
        var step = await model.CheckNowAsync();
        ShowUnlessOffered(step);
    }

    private void ShowUnlessOffered(UpdateStep step)
    {
        if (!step.ShowsUpdate)
        {
            showMessage(step.Text);
        }
    }

    private async Task InstallAsync()
    {
        var step = await model.DownloadAsync();
        var problem = await InstallReady(step);
        QuitOrShow(problem);
    }

    private Task<string?> InstallReady(UpdateStep step)
    {
        if (step.File is null)
        {
            return Task.FromResult<string?>(step.Text);
        }
        return install(step.File);
    }

    private void QuitOrShow(string? problem)
    {
        if (problem is null)
        {
            quit();
            return;
        }
        model.Forget();
        showMessage(problem);
    }
}
