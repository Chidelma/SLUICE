namespace Sluice.Kit;

public sealed record FormStep(FormStepKind Kind, string Text)
{
    public static readonly FormStep Editing = new(FormStepKind.Editing, string.Empty);

    public static readonly FormStep Working = new(FormStepKind.Working, SluiceText.Checking);

    public static readonly FormStep Connected = new(FormStepKind.Connected, SluiceText.ConnectionWorks);

    public static FormStep Added(string id) => new(FormStepKind.Added, id);

    public static FormStep Failed(string message) => new(FormStepKind.Failed, message);
}
