// Which months of a list of dates are open (panel.ts): a month the owner folded or unfolded stays
// so; the others follow `startsOpen`.

export class Folds {
  private toggled = $state<Record<string, boolean>>({});

  isOpen = (month: { key: string; startsOpen: boolean }) => this.toggled[month.key] ?? month.startsOpen;

  toggle = (month: { key: string; startsOpen: boolean }) => {
    this.toggled[month.key] = !this.isOpen(month);
  };

  // The months open: each of `starting` (the months that start open) not folded, and each unfolded.
  openKeys = (starting: string[]): string[] => {
    const unfolded = Object.keys(this.toggled).filter((key) => this.toggled[key]);
    return [...new Set([...starting.filter((key) => this.toggled[key] ?? true), ...unfolded])];
  };
}
