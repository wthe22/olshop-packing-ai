// The steps of a problem's Fix, one at a time: each unknown logo, each run of pages with no Order ID,
// each group of orders with an unknown courier, each order with no tracking ID; the shops with no
// account and the orders whose copies differ are one step each. The dialog renders `current`; this
// class decides what comes next, so the flow is tested without a window.
//
//   an answer    → the back end puts it in the batch and returns the read as it now is; the step is
//                  done, and a step that answer put right too is never shown
//   Skip         → the step is passed over; nothing is sent
//   Close, Esc   → the dialog's: the fix ends, what was answered stays answered

import type { LogoView, ReadResult } from "./api/batch";
import type { CourierQuestion, OrderIdQuestion, TrackingIdQuestion } from "./api/read";
import type { ProblemKind } from "./findings";
import { changed } from "./repeats";

export type Question =
  | { kind: "order_id"; key: string; asked: OrderIdQuestion }
  | { kind: "tracking_id"; key: string; asked: TrackingIdQuestion }
  | { kind: "courier"; key: string; asked: CourierQuestion };

export type Step = Question | { kind: "logo"; key: string; logo: LogoView } | { kind: "shops" | "picks"; key: string };

// The steps a Fix of `kind` has in the read as it now is, in the order they are shown.
export function stepsOf(kind: ProblemKind, result: ReadResult): Step[] {
  const { order_ids, tracking_ids, couriers } = result.questions;
  switch (kind) {
    case "unknown_logo":
      return result.logos.map((logo): Step => ({ kind: "logo", key: logo.hash, logo }));
    case "no_order_id":
      return order_ids.map((asked): Step => ({ kind: "order_id", key: `${asked.at.input}:${asked.at.page}`, asked }));
    case "courier_unknown":
      return couriers.map((asked): Step => ({ kind: "courier", key: asked.key, asked }));
    case "no_tracking_id":
      return tracking_ids.map((asked): Step => ({ kind: "tracking_id", key: asked.order_id, asked }));
    case "no_account":
      return result.shops.shops.length > 0 ? [{ kind: "shops", key: "shops" }] : [];
    case "differs":
      return changed(result.repeats).length > 0 ? [{ kind: "picks", key: "picks" }] : [];
  }
}

export class FixSteps {
  private readonly passed = new Set<string>();
  private result: ReadResult;
  readonly kind: ProblemKind;

  constructor(kind: ProblemKind, result: ReadResult) {
    this.kind = kind;
    this.result = result;
  }

  private get left(): Step[] {
    return stepsOf(this.kind, this.result).filter((step) => !this.passed.has(step.key));
  }

  // The step to show now, or `null` once none is left.
  get current(): Step | null {
    return this.left[0] ?? null;
  }

  // Which step of how many: those passed, then those left; a step an answer put right too is no more
  // counted.
  get place(): { at: number; of: number } {
    return { at: this.passed.size + 1, of: this.passed.size + this.left.length };
  }

  // The read as it now is.
  get latest(): ReadResult {
    return this.result;
  }

  // The step shown was answered: the read as it now is. A step still there after its answer is not
  // shown again.
  answered(result: ReadResult): void {
    const step = this.current;
    if (step) this.passed.add(step.key);
    this.result = result;
  }

  // An answer that is not about the step shown (a pick among several): the read as it now is.
  update(result: ReadResult): void {
    this.result = result;
  }

  // *Skip*, *I don't know*: the step shown is passed over.
  skip(): void {
    const step = this.current;
    if (step) this.passed.add(step.key);
  }
}
