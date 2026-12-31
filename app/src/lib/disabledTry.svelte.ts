// *Try disabled profiles* on a question of the read (new-batch.md): the label profiles that are off, each
// tried alone on the label, as if it were on. A dialog keeps one of these: the fits found for the
// question shown, which take the answers' place until **Back**, or that none fits.

import type { DisabledFit } from "./api/read";

// What the caller does for the question shown; none when every profile is on.
export interface TryDisabled {
  // The fits; null when the back end refused, which the caller shows.
  find: () => Promise<DisabledFit[] | null>;
  // **Use**: what the profile reads, for this batch only.
  use: (fit: DisabledFit) => void;
  // **Enable**: the profile switched on in parser.toml, and the batch read again.
  enable: (fit: DisabledFit) => void;
}

export class DisabledTry {
  // The question tried, by its key, and what was found for it.
  private key = $state<string | null>(null);
  private found = $state<DisabledFit[]>([]);
  // Trying is on its way: the button waits.
  busy = $state(false);

  // The fits found for the question `key`; null when it was not tried, none fits, or after **Back**.
  fits(key: string): DisabledFit[] | null {
    return this.key === key && this.found.length > 0 ? this.found : null;
  }

  // Whether the question `key` was tried and no profile that is off fits it.
  none(key: string): boolean {
    return this.key === key && this.found.length === 0;
  }

  run = async (key: string, find: () => Promise<DisabledFit[] | null>) => {
    this.busy = true;
    const found = await find();
    this.busy = false;
    if (found === null) return;
    this.key = key;
    this.found = found;
  };

  // **Back**, or an answer given: the question's own answers again.
  back = () => {
    this.key = null;
    this.found = [];
  };
}
