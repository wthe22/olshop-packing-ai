// The Parse rules page's state (parse-rules.md): every part of `parser.toml`, read each time the
// page opens, and the form open on it: the courier form for **Add** or **Change**, the label
// profile form, or a list form. Each write returns the rules as written. The markup is in
// `ParseRulesScreen.svelte`.

import { addCourier, deleteCourier, renameCourier, type Courier, type NewCourier } from "./api/couriers";
import {
  addProfile,
  changeProfile,
  deleteProfile,
  forgetNotCouriers,
  parseRules,
  writeList,
  type ListEdit,
  type ListKind,
  type ParseRules,
  type Profile,
} from "./api/parseRules";
import { confirmBox } from "./confirm.svelte";
import { texts } from "../texts";

// What a new profile's form starts from.
export const newProfile = (courier: string): Profile => ({
  name: "",
  courier_code: courier,
  enabled: true,
  logos: [],
  tracking_ids: [],
  keywords: [],
});

export class ParseRulesPage {
  rules = $state<ParseRules | null>(null);
  // Why the rules could not be read or written; null when they were.
  error = $state<string | null>(null);
  // The courier form: `new` for **Add**, else the code of the courier **Change** opened it for.
  editing = $state<string | "new" | null>(null);
  // The profile form: `new` for **Add**, else the name of the profile **Change** opened it for.
  profile = $state<{ name: string | null } | null>(null);
  // The list form open; null when none is.
  list = $state<ListKind | null>(null);

  // The courier the form is open for, as written now.
  get courier(): Courier | null {
    const code = this.editing;
    return this.rules?.couriers.find((courier) => courier.code === code) ?? null;
  }

  // The profile the form is open for, as written now; a new one for **Add**.
  get shownProfile(): Profile | null {
    const open = this.profile;
    if (open === null || this.rules === null) return null;
    if (open.name === null) return newProfile(this.rules.couriers[0]?.code ?? "");
    return this.rules.profiles.find((profile) => profile.name === open.name) ?? null;
  }

  // How many label profiles name the courier.
  profilesOf = (code: string): number =>
    this.rules?.profiles.filter((profile) => profile.courier_code === code).length ?? 0;

  // The courier's name, or its code when the file has none.
  courierName = (code: string): string => this.rules?.couriers.find((c) => c.code === code)?.name ?? code;

  load = async () => {
    try {
      this.rules = await parseRules();
      this.error = null;
    } catch (e) {
      this.error = String(e);
    }
  };

  // The courier written and the form closed: **Add** makes it with a profile of its name, **Change**
  // gives it another name. The error to show in the form, or null.
  saveCourier = async (edit: NewCourier): Promise<string | null> => {
    const editing = this.editing;
    if (editing === null) return null;
    return this.closing(
      () => (editing === "new" ? addCourier(edit) : renameCourier(editing, edit.name)),
      () => (this.editing = null),
    );
  };

  saveProfile = async (edit: Profile): Promise<string | null> => {
    const open = this.profile;
    if (open === null) return null;
    return this.closing(
      () => (open.name === null ? addProfile(edit) : changeProfile(open.name, edit)),
      () => (this.profile = null),
    );
  };

  saveList = async (edit: ListEdit): Promise<string | null> =>
    this.closing(
      () => writeList(edit),
      () => (this.list = null),
    );

  // **Delete** on the courier form: asked first; the form closes.
  deleteCourier = async (courier: Courier) => {
    const ask = texts.couriers.askDelete(courier.name, courier.code, this.profilesOf(courier.code));
    if (!(await confirmBox.ask(ask))) return;
    if (await this.write(() => deleteCourier(courier.code))) this.editing = null;
  };

  // **Delete** on the profile form: asked first; the form closes.
  deleteProfile = async (name: string) => {
    if (!(await confirmBox.ask(texts.profiles.askDelete(name)))) return;
    if (await this.write(() => deleteProfile(name))) this.profile = null;
  };

  forgetNotCouriers = async () => {
    const n = this.rules?.not_couriers ?? 0;
    if (!(await confirmBox.ask(texts.parseRules.askForgetNot(n)))) return;
    await this.write(forgetNotCouriers);
  };

  // A form's write: the rules as written and the form closed, or the error to show in it.
  private closing = async (run: () => Promise<ParseRules>, close: () => void): Promise<string | null> => {
    try {
      this.rules = await run();
    } catch (e) {
      return String(e);
    }
    close();
    return null;
  };

  // Whether it was written; the error is shown on the page.
  private write = async (run: () => Promise<ParseRules>): Promise<boolean> => {
    try {
      this.rules = await run();
      this.error = null;
      return true;
    } catch (e) {
      this.error = String(e);
      return false;
    }
  };
}
