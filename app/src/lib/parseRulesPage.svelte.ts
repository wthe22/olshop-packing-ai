// The Parse rules page's state (parse-rules.md): every part of `parser.toml`, read each time the
// page opens, the tab shown, and the form open in place of its table: the courier form for **+ New
// courier** or **Change**, or the label profile form. The lists are forms of their own tabs. A tab
// left with unsaved changes asks first. Each write returns the rules as written. The markup is in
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

export type Tab = "couriers" | "profiles" | ListKind;

export const tabs: Tab[] = ["couriers", "profiles", "order_id", "ship_by", "packing_list"];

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
  tab = $state<Tab>("couriers");
  // The courier form: `new` for **+ New courier**, else the code of the courier **Change** opened it for.
  editing = $state<string | "new" | null>(null);
  // The profile form: a null name for **+ New profile**, else the profile **Change** opened it for.
  profile = $state<{ name: string | null } | null>(null);
  // Whether the form shown differs from the file; the form sets it.
  dirty = $state(false);
  // Counts the list forms drawn anew, after **Save** or **Cancel**, so they show the file again.
  listDrawn = $state(0);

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

  // The label profiles that name the courier.
  profilesOf = (code: string): Profile[] =>
    this.rules?.profiles.filter((profile) => profile.courier_code === code) ?? [];

  // The label profiles a courier after another, in the couriers' order, so a courier's profiles stand
  // together; in file order within one courier. Their order in the file reads nothing.
  byCourier = (): Profile[] => {
    const rules = this.rules;
    if (rules === null) return [];
    const place = (code: string) => {
      const at = rules.couriers.findIndex((courier) => courier.code === code);
      return at === -1 ? rules.couriers.length : at;
    };
    return [...rules.profiles].sort((a, b) => place(a.courier_code) - place(b.courier_code));
  };

  // The courier's name, or its code when the file has none.
  courierName = (code: string): string => this.rules?.couriers.find((c) => c.code === code)?.name ?? code;

  // The tab shown, its table back; unsaved changes are asked about first. The tab shown again closes
  // its form.
  go = async (tab: Tab) => {
    if (this.dirty && !(await confirmBox.ask(texts.parseRules.askDiscard))) return;
    this.close();
    this.tab = tab;
  };

  // The form closed, its table back; a list drawn as the file has it.
  close = () => {
    this.editing = null;
    this.profile = null;
    this.dirty = false;
    this.listDrawn += 1;
  };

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
    return this.closing(() => (editing === "new" ? addCourier(edit) : renameCourier(editing, edit.name)));
  };

  saveProfile = async (edit: Profile): Promise<string | null> => {
    const open = this.profile;
    if (open === null) return null;
    return this.closing(() => (open.name === null ? addProfile(edit) : changeProfile(open.name, edit)));
  };

  saveList = async (edit: ListEdit): Promise<string | null> => this.closing(() => writeList(edit));

  // **Delete** on the courier form: asked first; the form closes.
  deleteCourier = async (courier: Courier) => {
    const ask = texts.couriers.askDelete(courier.name, courier.code, this.profilesOf(courier.code).length);
    if (!(await confirmBox.ask(ask))) return;
    if (await this.write(() => deleteCourier(courier.code))) this.close();
  };

  // **Delete** on the profile form: asked first; the form closes.
  deleteProfile = async (name: string) => {
    if (!(await confirmBox.ask(texts.profiles.askDelete(name)))) return;
    if (await this.write(() => deleteProfile(name))) this.close();
  };

  forgetNotCouriers = async () => {
    const n = this.rules?.not_couriers ?? 0;
    if (!(await confirmBox.ask(texts.parseRules.askForgetNot(n)))) return;
    await this.write(forgetNotCouriers);
  };

  // A form's write: the rules as written and the form closed, or the error to show in it.
  private closing = async (run: () => Promise<ParseRules>): Promise<string | null> => {
    try {
      this.rules = await run();
    } catch (e) {
      return String(e);
    }
    this.close();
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
