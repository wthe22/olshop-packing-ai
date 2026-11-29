// The logo prompt's flow: after a read and
// before the Plan screen, each unseen logo of the batch is asked about once, then each instant
// tag no courier holds (asked the same way, without *Not a courier*). The screen renders
// `current`; this class decides what happens next, so the flow is tested without a window.
//
//   a courier name    → the back end names the orders whose tracking-ID form agrees
//   Not a courier     → the back end names nothing
//   I don't know, Esc → `skip`: nothing is named, and the logo asks again in the next batch
//   Skip all          → stop asking for the rest of this batch; nothing is sent
//
// The answers go straight to the open draft of the running app; *Skip all* is this module's
// alone (nothing is written for it).

import type { LogoAnswer, LogoView, ReadResult, TagView } from "./api/batch";

// Sends one answer to the back end and returns the refreshed read result (`answerLogo` in
// `api/batch.ts`).
export type AnswerLogo = (hash: string, answer: LogoAnswer) => Promise<ReadResult>;
// The same for one instant tag (`answerTag`).
export type AnswerTag = (tag: string, answer: LogoAnswer) => Promise<ReadResult>;

// What the prompt asks about: a logo (it has a `hash`) or an instant tag.
export type Asked = LogoView | TagView;

// Whether a read needs the prompt before the Plan screen: false when the courier data knows
// every logo of the batch, and the Plan opens at once.
export function needsLogoPrompt(result: ReadResult): boolean {
  return result.logos.length > 0 || result.tags.length > 0;
}

// One batch's logo prompt: the unseen logos in first-seen order, the one being asked about, and
// the latest read result (for the Plan screen).
export class LogoPrompt {
  private readonly answered = new Set<string>();
  private readonly answeredTags = new Set<string>();
  private stopped = false;
  private result: ReadResult;
  private readonly answerLogo: AnswerLogo;
  private readonly answerTag: AnswerTag;

  constructor(result: ReadResult, answerLogo: AnswerLogo, answerTag: AnswerTag) {
    this.result = result;
    this.answerLogo = answerLogo;
    this.answerTag = answerTag;
  }

  // Whether the read needs the prompt at all.
  get needed(): boolean {
    return needsLogoPrompt(this.result);
  }

  // The logo or tag to ask about now, or `null` when the batch has no more prompts (every one
  // answered, or *Skip all*).
  get current(): Asked | null {
    if (this.stopped) return null;
    return (
      this.result.logos.find((logo) => !this.answered.has(logo.hash)) ??
      this.result.tags.find((tag) => !this.answeredTags.has(tag.tag)) ??
      null
    );
  }

  // The latest read result, for the Plan screen.
  get latest(): ReadResult {
    return this.result;
  }

  // Answer the logo shown now and move on to the next; nothing happens when the list is done.
  async answer(answer: LogoAnswer): Promise<void> {
    const asked = this.current;
    if (!asked) return;
    // Marked before the call: an answer is spent even if the request fails, so the same one is
    // never asked twice.
    if ("hash" in asked) {
      this.answered.add(asked.hash);
      this.result = await this.answerLogo(asked.hash, answer);
    } else {
      this.answeredTags.add(asked.tag);
      this.result = await this.answerTag(asked.tag, answer);
    }
  }

  // *Skip all*: stop asking for the rest of this batch. Nothing is sent; what was answered
  // before stays applied.
  skipAll(): void {
    this.stopped = true;
  }
}
