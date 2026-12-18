using System.Threading.Tasks;
using Avalonia.Controls;

namespace Sluice;

public static class ConfirmDialog
{
    public static Task<bool> AskAsync(Window owner, string title, string detail, string action, string cancelText)
    {
        var confirm = DialogWindow.Button(action, false);
        var cancel = DialogWindow.Button(cancelText, true);
        var dialog = DialogWindow.Make(title, FormRows.Wrapped(detail), cancel, confirm);
        confirm.Click += (_, _) => dialog.Close(true);
        cancel.Click += (_, _) => dialog.Close(false);
        return dialog.ShowDialog<bool>(owner);
    }
}
