// The Parse rules page's state (parse-rules.md): every part of `parser.toml`, read each time the
// page opens, the tab shown, and whether Couriers and Label profiles are viewed (their tables, to read
// and copy from) or edited (a list of them beside the form of the one open). **Save** writes and the
// form stays; **View** brings the table back. The lists are forms of their own tabs, but for the images
// that are not couriers, opened from the label profiles' list while editing. A tab left, the
// table brought back, or another one opened, with unsaved changes asks first. Each write returns the
// rules as written. The markup is in `ParseRulesScreen.svelte`.

import { addCourier, deleteCourier, renameCourier, type Courier, type NewCourier } from "./api/couriers";
import {
  addProfile,
  byCourier,
  byName,
  DEFAULT_PROFILE,
  changeProfile,
  courierProfiles,
  deleteProfile,
  moveLogo,
  parseRules,
  writeList,
  type ItemNamesEdit,
  type ListEdit,
  type ListKind,
  type LogoTarget,
  type ParseRules,
  type Profile,
} from "./api/parseRules";
import { itemNameSeparators, setItemNameSeparators } from "./api/itemNames";
import { confirmBox } from "./confirm.svelte";
import type { PickGroup } from "./PickList.svelte";
import type { LogoAnswer } from "./api/batch";
import { texts } from "../texts";

export type Tab = "couriers" | "profiles" | Exclude<ListKind, "not_courier"> | "item_names";

export type Mode = "view" | "edit";

// A profile's line in the list beside its form: its courier and its name.
const profileKey = (courier: string, name: string) => `${courier}\n${name}`;

// The line under the profiles that opens the images that are not couriers.
const NOT_COURIERS = "\nnot-couriers";

// The rules as the page shows them: the couriers A–Z, wherever the file has them.
const shown = (rules: ParseRules): ParseRules => ({ ...rules, couriers: [...rules.couriers].sort(byName) });

export const tabs: Tab[] = ["couriers", "profiles", "order_id", "ship_by", "packing_list", "item_names"];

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
  // `onItemNames`: the separators were written, and the names on the screen under the page follow.
  constructor(private onItemNames: () => void = () => {}) {}

  rules = $state<ParseRules | null>(null);
  // The separators of item names, of `config.toml`.
  separators = $state<string[]>([]);
  // Why the rules could not be read or written; null when they were.
  error = $state<string | null>(null);
  tab = $state<Tab>("couriers");
  // Couriers and Label profiles: their tables, or a form beside the list of them.
  mode = $state<Mode>("view");
  // The courier form: `new` for **+ New courier**, else the code of the courier it is open for.
  editing = $state<string | "new" | null>(null);
  // The profile form: its courier's code, and the name of the profile it was opened for; a null name
  // for a new profile of that courier.
  profile = $state<{ courier: string; name: string | null } | null>(null);
  // Whether the form of the images that are not couriers is open, in the profile form's place.
  notCouriers = $state(false);
  // Whether the form shown differs from the file; the form sets it.
  dirty = $state(false);
  // Counts the forms drawn anew, after **Save** or **Reset**, so they show the file again.
  drawn = $state(0);

  // The courier the form is open for, as written now.
  get courier(): Courier | null {
    const code = this.editing;
    return this.rules?.couriers.find((courier) => courier.code === code) ?? null;
  }

  // The profile the form is open for, as written now; a new one for **Add**, named *Default* when its
  // courier has no profile of that name yet.
  get shownProfile(): Profile | null {
    const open = this.profile;
    if (open === null || this.rules === null) return null;
    if (open.name === null) {
      const taken = this.profilesOf(open.courier).some(
        (profile) => profile.name.toLowerCase() === DEFAULT_PROFILE.toLowerCase(),
      );
      return { ...newProfile(open.courier), name: taken ? "" : DEFAULT_PROFILE };
    }
    return (
      this.rules.profiles.find((profile) => profile.courier_code === open.courier && profile.name === open.name) ??
      null
    );
  }

  // What the open profile form is titled: its courier, then its name.
  get profileTitle(): string {
    const open = this.profile;
    if (open === null) return "";
    return texts.parseRules.profileTitle(this.courierName(open.courier), open.name ?? texts.parseRules.newProfile);
  }

  // The label profiles that name the courier, A–Z.
  profilesOf = (code: string): Profile[] => (this.rules ? courierProfiles(this.rules, code) : []);

  // The IDs of the couriers written, which a new one cannot have.
  get codes(): string[] {
    return this.rules?.couriers.map((courier) => courier.code) ?? [];
  }

  // The courier's name, or its code when the file has none.
  courierName = (code: string): string => this.rules?.couriers.find((c) => c.code === code)?.name ?? code;

  // The list beside the courier form: every courier, a new one under them while its form is open.
  get courierGroups(): PickGroup[] {
    const couriers = this.rules?.couriers ?? [];
    return [
      {
        key: "couriers",
        head: null,
        items: couriers.map((courier) => ({ key: courier.code, name: courier.name, off: false })),
        extra: this.editing === "new" ? { text: texts.parseRules.newCourier, open: true } : null,
        onAdd: null,
      },
    ];
  }

  // The list beside the profile form: every courier, its profiles A–Z under it, *New profile* under the
  // courier one is being made for, *No label profile* under one with none; *Not couriers* at the end.
  get profileGroups(): PickGroup[] {
    const open = this.profile;
    const couriers: PickGroup[] = (this.rules?.couriers ?? []).map((courier) => {
      const list = this.profilesOf(courier.code);
      const making = open !== null && open.name === null && open.courier === courier.code;
      return {
        key: courier.code,
        head: courier.name,
        items: list.map((profile) => ({
          key: profileKey(courier.code, profile.name),
          name: profile.name,
          off: !profile.enabled,
        })),
        extra: making
          ? { text: texts.parseRules.newProfile, open: true }
          : list.length === 0
            ? { text: texts.parseRules.noProfile, open: false }
            : null,
        onAdd: () => void this.openProfile(courier.code, null),
      };
    });
    const strips: PickGroup = {
      key: NOT_COURIERS,
      head: null,
      items: [{ key: NOT_COURIERS, name: texts.parseRules.notCouriersItem, off: false }],
      extra: null,
      onAdd: null,
      apart: true,
    };
    return [...couriers, strips];
  }

  // The line open in the list beside the profile form; null for a new one.
  get profileOpen(): string | null {
    if (this.notCouriers) return NOT_COURIERS;
    const open = this.profile;
    return open === null || open.name === null ? null : profileKey(open.courier, open.name);
  }

  // A line of the list beside the profile form pressed.
  pickProfile = (key: string) => {
    if (key === NOT_COURIERS) {
      void this.openNotCouriers();
      return;
    }
    const [courier, name] = key.split("\n");
    void this.openProfile(courier, name);
  };

  // The tab shown; unsaved changes are asked about first. Viewing, its table; editing, its first one.
  go = async (tab: Tab) => {
    if (tab === this.tab) return;
    if (!(await this.leave())) return;
    this.close();
    this.tab = tab;
    if (this.mode === "edit") this.openFirst();
  };

  // **View** or **Edit**; unsaved changes are asked about first. **Edit** opens the first one.
  setMode = async (mode: Mode) => {
    if (mode === this.mode) return;
    if (!(await this.leave())) return;
    this.close();
    this.mode = mode;
    if (mode === "edit") this.openFirst();
  };

  // The profile form opened for a profile, or a new one of the courier (null); from the list beside
  // the form, or from a courier's **+** on the table. Unsaved changes are asked about first.
  openProfile = async (courier: string, name: string | null) => {
    const open = this.profile;
    if (open !== null && open.courier === courier && open.name === name) return;
    if (!(await this.leave())) return;
    this.dirty = false;
    this.mode = "edit";
    this.notCouriers = false;
    this.profile = { courier, name };
  };

  // The form of the images that are not couriers opened; unsaved changes are asked about first.
  openNotCouriers = async () => {
    if (this.notCouriers) return;
    if (!(await this.leave())) return;
    this.dirty = false;
    this.profile = null;
    this.notCouriers = true;
  };

  // The courier form opened for a courier, or a new one; unsaved changes are asked about first.
  openCourier = async (code: string | "new") => {
    if (this.editing === code) return;
    if (!(await this.leave())) return;
    this.dirty = false;
    this.mode = "edit";
    this.editing = code;
  };

  // The tab's first one open: the first courier, or the first courier's first profile; a new one when
  // there is none, and the images that are not couriers when there is no courier to make one for.
  private openFirst() {
    const couriers = this.rules?.couriers ?? [];
    if (this.tab === "couriers") {
      this.editing = couriers[0]?.code ?? "new";
      return;
    }
    if (this.tab !== "profiles") return;
    for (const courier of couriers) {
      const first = this.profilesOf(courier.code)[0];
      if (first) {
        this.profile = { courier: courier.code, name: first.name };
        return;
      }
    }
    if (couriers.length > 0) this.profile = { courier: couriers[0].code, name: null };
    else this.notCouriers = true;
  }

  // Whether the form may be left: nothing unsaved, or the owner discards it.
  private leave = async (): Promise<boolean> =>
    !this.dirty || (await confirmBox.ask(texts.parseRules.askDiscard));

  // No form open; a list drawn as the file has it.
  close = () => {
    this.editing = null;
    this.profile = null;
    this.notCouriers = false;
    this.dirty = false;
    this.drawn += 1;
  };

  load = async () => {
    try {
      const [rules, separators] = await Promise.all([parseRules(), itemNameSeparators()]);
      this.separators = separators;
      this.rules = shown(rules);
      this.error = null;
    } catch (e) {
      this.error = String(e);
    }
  };

  // The courier written, its form staying open on it: **+ New courier** makes it under its ID, with no
  // label profile; its form gives it another name. The error to show in the form, or null.
  saveCourier = async (edit: NewCourier): Promise<string | null> => {
    const editing = this.editing;
    if (editing === null) return null;
    return this.staying(
      () => (editing === "new" ? addCourier(edit) : renameCourier(editing, edit.name)),
      () => {
        this.editing = editing === "new" ? edit.code : editing;
      },
    );
  };

  // The profile written, its form staying open on it, under the courier and the name it was saved with.
  saveProfile = async (edit: Profile): Promise<string | null> => {
    const open = this.profile;
    if (open === null) return null;
    const name = open.name;
    return this.staying(
      () => (name === null ? addProfile(edit) : changeProfile(open.courier, name, edit)),
      (rules) => {
        const typed = edit.name.trim().toLowerCase();
        const saved = rules.profiles.find(
          (profile) => profile.courier_code === edit.courier_code && profile.name.toLowerCase() === typed,
        );
        this.profile = { courier: edit.courier_code, name: saved?.name ?? edit.name.trim() };
      },
    );
  };

  saveList = async (edit: ListEdit | ItemNamesEdit): Promise<string | null> => {
    if (edit.kind !== "item_names") return this.staying(() => writeList(edit), () => {});
    try {
      this.separators = await setItemNameSeparators(edit.entries);
    } catch (e) {
      return String(e);
    }
    this.resetList();
    this.onItemNames();
    return null;
  };

  // A list's **Reset**: drawn again as the file has it.
  resetList = () => {
    this.dirty = false;
    this.drawn += 1;
  };

  // **Delete** on the courier form: asked first; the first courier opens.
  deleteCourier = async (courier: Courier) => {
    const ask = texts.couriers.askDelete(courier.name, courier.code, this.profilesOf(courier.code).length);
    if (!(await confirmBox.ask(ask))) return;
    if (await this.write(() => deleteCourier(courier.code))) this.reopen();
  };

  // **Delete** on the profile form: asked first; the first profile opens.
  // Where **Move to** can give a logo of the profile open (or of the images that are not couriers,
  // `null`): every other profile that is on, in the order the logo question offers them, then *Not a
  // courier*.
  logoTargets = (from: { courier: string; name: string } | null): LogoTarget[] => {
    const rules = this.rules;
    if (rules === null) return [];
    const on = rules.profiles.filter((profile) => profile.enabled);
    const alone = (code: string) => on.filter((profile) => profile.courier_code === code).length === 1;
    const others = byCourier(
      on.filter((profile) => from === null || profile.courier_code !== from.courier || profile.name !== from.name),
      (profile) => profile.courier_code,
    ).map((profile) => ({
      label: texts.logo.profile(this.courierName(profile.courier_code), profile.name, alone(profile.courier_code)),
      to: { kind: "profile" as const, courier: profile.courier_code, name: profile.name },
    }));
    return from === null ? others : [...others, { label: texts.logo.notCourier, to: { kind: "not_courier" } }];
  };

  // A logo moved at once, its note with it; unsaved changes are asked about first, and the form is
  // drawn again as the file now has it.
  moveLogo = async (hash: string, to: LogoAnswer) => {
    if (!(await this.leave())) return;
    if (!(await this.write(() => moveLogo(hash, to)))) return;
    this.dirty = false;
    this.drawn += 1;
  };

  deleteProfile = async (courier: string, name: string) => {
    if (!(await confirmBox.ask(texts.profiles.askDelete(this.courierName(courier), name)))) return;
    if (await this.write(() => deleteProfile(courier, name))) this.reopen();
  };

  private reopen() {
    this.close();
    this.openFirst();
  }

  // A form's write: the rules as written and the form drawn again on what was saved (`then` picks
  // it), or the error to show in it.
  private staying = async (run: () => Promise<ParseRules>, then: (rules: ParseRules) => void): Promise<string | null> => {
    let rules: ParseRules;
    try {
      rules = await run();
    } catch (e) {
      return String(e);
    }
    this.rules = shown(rules);
    then(rules);
    this.dirty = false;
    this.drawn += 1;
    return null;
  };

  // Whether it was written; the error is shown on the page.
  private write = async (run: () => Promise<ParseRules>): Promise<boolean> => {
    try {
      this.rules = shown(await run());
      this.error = null;
      return true;
    } catch (e) {
      this.error = String(e);
      return false;
    }
  };
}
