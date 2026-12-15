// The questions after the logos and tags, before the accounts: each page that names no Order ID,
// then each order whose tracking ID was not read, then each group of orders whose courier the clues
// do not name. The screen renders `current`; this class decides what comes next, so the flow is
// tested without a window.
//
//   an answer   → the back end reads the draft again with it; the read as it now is comes back,
//                 and a question it still holds is asked again
//   Skip, Esc   → this question is passed over; nothing is sent
//   Skip all    → the rest of this kind is passed over; nothing is sent
//   Abort       → the screen's: the read is discarded

import type { ReadResult } from "./api/batch";
import type { CourierQuestion, OrderIdQuestion, TrackingIdQuestion } from "./api/read";

export type Question =
  | { kind: "order_id"; key: string; asked: OrderIdQuestion }
  | { kind: "tracking_id"; key: string; asked: TrackingIdQuestion }
  | { kind: "courier"; key: string; asked: CourierQuestion };

// Every question the read holds, in the order they are asked.
export function questionsOf(result: ReadResult): Question[] {
  const { order_ids, tracking_ids, couriers } = result.questions;
  return [
    ...order_ids.map((asked): Question => ({ kind: "order_id", key: `${asked.at.input}:${asked.at.page}`, asked })),
    ...tracking_ids.map((asked): Question => ({ kind: "tracking_id", key: asked.order_id, asked })),
    ...couriers.map((asked): Question => ({ kind: "courier", key: asked.key, asked })),
  ];
}

// Whether a read asks any of these questions.
export const needsQuestions = (result: ReadResult): boolean => questionsOf(result).length > 0;

export class ReadQuestions {
  private readonly skipped = new Set<string>();
  private readonly skippedKinds = new Set<Question["kind"]>();
  private result: ReadResult;

  constructor(result: ReadResult) {
    this.result = result;
  }

  // The question to ask now, or `null` when none is left.
  get current(): Question | null {
    return (
      questionsOf(this.result).find(
        (question) => !this.skippedKinds.has(question.kind) && !this.skipped.has(`${question.kind}/${question.key}`),
      ) ?? null
    );
  }

  // The latest read result.
  get latest(): ReadResult {
    return this.result;
  }

  // An answer came back: the read as it now is.
  answered(result: ReadResult): void {
    this.result = result;
  }

  // *Skip*: the question shown is passed over.
  skip(): void {
    const question = this.current;
    if (question) this.skipped.add(`${question.kind}/${question.key}`);
  }

  // *Skip all*: the rest of the kind shown is passed over.
  skipAll(): void {
    const question = this.current;
    if (question) this.skippedKinds.add(question.kind);
  }
}
