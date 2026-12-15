// Settings' Couriers group (settings.md): the couriers of `parser.toml`, read each time Settings
// opens, and the courier its dialog is open for, by **Add** or **Change**. The markup is in
// `SettingsScreen.svelte`.

import { addCourier, changeCourier, couriersList, type Courier, type CourierEdit } from "./api/couriers";

export class CourierList {
  list = $state<Courier[]>([]);
  // Why the couriers could not be read; null when they were.
  error = $state<string | null>(null);
  // The dialog: `new` for **Add**, else the courier **Change** opened it for; null when closed.
  editing = $state<Courier | "new" | null>(null);

  load = async () => {
    try {
      this.list = await couriersList();
      this.error = null;
    } catch (e) {
      this.error = String(e);
    }
  };

  // The edit written and the dialog closed; the error to show in it, or null.
  save = async (edit: CourierEdit): Promise<string | null> => {
    const editing = this.editing;
    if (editing === null) return null;
    try {
      this.list = editing === "new" ? await addCourier(edit) : await changeCourier(editing.code, edit);
    } catch (e) {
      return String(e);
    }
    this.editing = null;
    return null;
  };
}

// What the dialog asks of `editing`: a courier with a form keeps one, since its logo names it only
// with a form; a new one or one without may go without.
export const asksOf = (editing: Courier | "new"): "required" | "optional" =>
  editing !== "new" && editing.tracking_id !== null ? "required" : "optional";
