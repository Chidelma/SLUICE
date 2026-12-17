using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;

namespace Sluice;

public static class AutomationNames
{
    public static void Set(DependencyObject element, string name) => AutomationProperties.SetName(element, name);
}
