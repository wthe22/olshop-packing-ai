// Read-only mode (start.md, *Read-only*): chosen at start; the screens
// offer nothing that writes, and the back end refuses a write. An archived date offers nothing that
// needs its PDFs. A past date opens read only too, until the switch at the foot of its page is off.

class Access {
  readOnly = $state(false);
  // The open date was made read only by the owner: a file of it was changed outside the program.
  date = $state(false);
  // The open date is archived: its PDFs were removed, so nothing that needs one is offered.
  archived = $state(false);
  // **View** on the line that names them.
  onView: () => void = () => {};
  // The past date the owner switched **Read only** off for, until a date is opened again. Never stored.
  edited = $state<string | null>(null);
  // The dates of the changes that did not finish and were left by **Open in Read-only**: their data may be wrong.
  unfinished = $state<string[]>([]);

  // A past date as it opens: what would change it, or make a PDF of it again, is greyed.
  pastLocked(day: string, today: string): boolean {
    return day < today && this.edited !== day;
  }

  // Nothing of the open date is written.
  get dateLocked(): boolean {
    return this.readOnly || this.date;
  }
}

export const access = new Access();
