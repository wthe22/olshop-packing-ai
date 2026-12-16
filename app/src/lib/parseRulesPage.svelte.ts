// The Parse rules page's state (parse-rules.md): every part of `parser.toml`, read each time the
// page opens, and the form open on it: the courier form for **Add** or **Change**, or a list form.
// Each write returns the rules as written. The markup is in `ParseRulesScreen.svelte`.

import { addCourier, changeCourier, type Courier, type CourierEdit } from "./api/couriers";
import {
  deleteCourier,
  forgetLogos,
  forgetNotCouriers,
  parseRules,
  writeList,
  type ListEdit,
  type ListKind,
  type ParseRules,
} from "./api/parseRules";
import { confirmBox } from "./confirm.svelte";
import { texts } from "../texts";

export class ParseRulesPage {
  rules = $state<ParseRules | null>(null);
  // Why the rules could not be read or written; null when they were.
  error = $state<string | null>(null);
  // The courier form: `new` for **Add**, else the code of the courier **Change** opened it for.
  editing = $state<string | "new" | null>(null);
  // The list form open; null when none is.
  list = $state<ListKind | null>(null);

  // The courier the form is open for, as written now.
  get courier(): Courier | null {
    const code = this.editing;
    return this.rules?.couriers.find((courier) => courier.code === code) ?? null;
  }

  load = async () => {
    try {
      this.rules = await parseRules();
      this.error = null;
    } catch (e) {
      this.error = String(e);
    }
  };

  // The courier written and the form closed; the error to show in it, or null.
  saveCourier = async (edit: CourierEdit): Promise<string | null> => {
    const editing = this.editing;
    if (editing === null) return null;
    try {
      if (editing === "new") await addCourier(edit);
      else await changeCourier(editing, edit);
      this.rules = await parseRules();
    } catch (e) {
      return String(e);
    }
    this.editing = null;
    return null;
  };

  saveList = async (edit: ListEdit): Promise<string | null> => {
    try {
      this.rules = await writeList(edit);
    } catch (e) {
      return String(e);
    }
    this.list = null;
    return null;
  };

  // **Forget** on the courier form: asked first; the form stays open on the courier.
  forgetLogos = async (courier: Courier) => {
    if (!(await confirmBox.ask(texts.couriers.askForget(courier.name, courier.logos)))) return;
    await this.write(() => forgetLogos(courier.code));
  };

  // **Delete** on the courier form: asked first; the form closes.
  deleteCourier = async (courier: Courier) => {
    if (!(await confirmBox.ask(texts.couriers.askDelete(courier.name, courier.code)))) return;
    if (await this.write(() => deleteCourier(courier.code))) this.editing = null;
  };

  forgetNotCouriers = async () => {
    const n = this.rules?.not_couriers ?? 0;
    if (!(await confirmBox.ask(texts.parseRules.askForgetNot(n)))) return;
    await this.write(forgetNotCouriers);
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

// What the courier form asks of `editing`: a courier with a form keeps one, since its logo names it
// only with a form; a new one or one without may go without.
export const asksOf = (courier: Courier | null): "required" | "optional" =>
  courier !== null && courier.tracking_id !== null ? "required" : "optional";
