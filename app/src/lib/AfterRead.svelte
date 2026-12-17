<script lang="ts">
  // What a read asks before the file list shows it, one question at a time: each unseen logo
  // (`logoPrompt.ts`), then each page with no Order ID, each order with no
  // tracking ID and each group of orders whose courier the clues do not name (`readQuestions.ts`);
  // then the accounts of the shops no account lists. `onDone` gets the read as it then is. *Abort*
  // on a question, or on the accounts, discards the read. Esc skips the question shown. While a label
  // profile is off, a logo, a courier and a tracking ID question offer to try those.
  import { onMount, untrack } from "svelte";
  import * as batch from "./api/batch";
  import { addCourier, setCourierForm, type NewCourier } from "./api/couriers";
  import { newCourierProfile, profilesOn } from "./api/parseRules";
  import * as read from "./api/read";
  import type { TryDisabled } from "./disabledTry.svelte";
  import { type Asked, LogoPrompt, needsLogoPrompt } from "./logoPrompt";
  import { type Question, ReadQuestions, needsQuestions } from "./readQuestions";
  import { needsShopPrompt } from "./shopPrompt";
  import LogoPromptDialog from "./LogoPrompt.svelte";
  import IdQuestion from "./IdQuestion.svelte";
  import CourierQuestion from "./CourierQuestion.svelte";
  import ShopPrompt from "./ShopPrompt.svelte";

  let {
    result,
    onDone,
    onAbort,
  }: {
    // The read that just ended.
    result: batch.ReadResult;
    onDone: (result: batch.ReadResult) => void;
    onAbort: () => void;
  } = $props();

  let couriers = $state<string[]>(untrack(() => result.couriers));
  let codes = $state<string[]>(untrack(() => result.courier_codes));
  let profiles = $state<batch.ProfileOn[]>(untrack(() => result.profiles));
  let anyDisabled = $state(untrack(() => result.any_disabled));
  let busy = $state(false);
  let error = $state<string | null>(null);

  // The logos.
  let logos = $state<LogoPrompt | null>(null);
  let asking = $state<Asked | null>(null);
  // The IDs and couriers.
  let flow = $state<ReadQuestions | null>(null);
  let question = $state<Question | null>(null);
  // The accounts.
  let shopCheck = $state<batch.ReadResult | null>(null);

  function start(read: batch.ReadResult) {
    if (!needsLogoPrompt(read)) return toQuestions(read);
    logos = new LogoPrompt(read, batch.answerLogo);
    asking = logos.current;
  }

  function toQuestions(read: batch.ReadResult) {
    logos = null;
    asking = null;
    if (!needsQuestions(read)) return toShops(read);
    flow = new ReadQuestions(read);
    question = flow.current;
  }

  function toShops(read: batch.ReadResult) {
    flow = null;
    question = null;
    if (needsShopPrompt(read.shops)) shopCheck = read;
    else onDone(read);
  }

  // One logo or tag answer (a courier, *Not a courier*, or *I don't know*/Esc, which send `skip`).
  function answerLogo(reply: batch.LogoAnswer): Promise<void> {
    return logoStep((prompt) => prompt.answer(reply));
  }

  async function logoStep(step: (prompt: LogoPrompt) => Promise<void>) {
    if (!logos || busy) return;
    busy = true;
    error = null;
    try {
      await step(logos);
    } catch (e) {
      error = String(e);
    }
    busy = false;
    anyDisabled = logos.latest.any_disabled;
    asking = logos.current;
    if (asking === null) toQuestions(logos.latest);
  }

  // *Try disabled* on the question shown, for the orders `asked`; none while every profile is on.
  function tryFor(asked: read.AskedOrders): TryDisabled | null {
    if (!anyDisabled) return null;
    const answer = (call: () => Promise<batch.ReadResult>) => {
      if (asking) void logoStep((prompt) => prompt.answerWith(call));
      else void send(call);
    };
    return {
      find: async () => {
        error = null;
        try {
          return await read.tryDisabled(asked);
        } catch (e) {
          error = String(e);
          return null;
        }
      },
      use: (fit) => answer(() => read.useDisabled(asked, fit.courier, fit.name)),
      enable: (fit) => answer(() => read.enableDisabled(fit.courier, fit.name)),
    };
  }

  // *New courier* on the logo prompt: the courier and its profile written, then the logo named it.
  async function newCourierForLogo(edit: NewCourier): Promise<string | null> {
    let made;
    try {
      const rules = await addCourier(edit);
      couriers = rules.couriers.map((courier) => courier.name);
      codes = rules.couriers.map((courier) => courier.code);
      profiles = profilesOn(rules);
      made = newCourierProfile(rules, edit.code);
    } catch (e) {
      return String(e);
    }
    await answerLogo({ kind: "profile", ...made });
    return null;
  }

  // An answer to an ID or courier question; the error, or null once the read came back.
  async function send(call: () => Promise<batch.ReadResult>, shown = true): Promise<string | null> {
    if (!flow || busy) return null;
    busy = true;
    error = null;
    let refused: string | null = null;
    try {
      const next = await call();
      couriers = next.couriers;
      codes = next.courier_codes;
      profiles = next.profiles;
      anyDisabled = next.any_disabled;
      flow.answered(next);
      question = flow.current;
      if (question === null) toShops(flow.latest);
    } catch (e) {
      refused = String(e);
      if (shown) error = refused;
    }
    busy = false;
    return refused;
  }

  function skip() {
    if (!flow) return;
    flow.skip();
    error = null;
    question = flow.current;
    if (question === null) toShops(flow.latest);
  }

  function skipAll() {
    if (!flow) return;
    flow.skipAll();
    error = null;
    question = flow.current;
    if (question === null) toShops(flow.latest);
  }

  function pick(name: string) {
    const asked = question;
    if (asked?.kind === "courier") send(() => read.giveCourier(asked.asked.order_ids, name));
  }

  function use(value: string) {
    const asked = question;
    if (asked?.kind === "order_id") send(() => read.giveOrderId(asked.asked.at, value));
    if (asked?.kind === "tracking_id") send(() => read.giveTrackingId(asked.asked.order_id, value));
  }

  function setForm(form: string): Promise<string | null> {
    const asked = question;
    if (asked?.kind === "order_id") return send(() => read.addOrderIdForm(form), false);
    const courier = asked?.kind === "tracking_id" ? asked.asked.courier : null;
    if (!courier) return Promise.resolve(null);
    return send(async () => {
      await setCourierForm(courier.code, form);
      return read.readDraftAgain();
    }, false);
  }

  // *New courier* on a question: written into `parser.toml`; a courier question then picks it.
  function newCourier(edit: NewCourier): Promise<string | null> {
    const asked = question;
    return send(async () => {
      await addCourier(edit);
      if (asked?.kind === "courier") return read.giveCourier(asked.asked.order_ids, edit.name);
      return read.readDraftAgain();
    }, false);
  }

  async function answerShops(answer: batch.ShopAnswer): Promise<string | null> {
    try {
      const next = await batch.answerShop(answer);
      shopCheck = null;
      onDone(next);
      return null;
    } catch (e) {
      return String(e);
    }
  }

  function skipShops() {
    const read = shopCheck;
    shopCheck = null;
    if (read) onDone(read);
  }

  onMount(() => {
    start(result);
    // Esc skips only the question shown; a form open in it takes the key first.
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      event.preventDefault();
      if (shopCheck) skipShops();
      else if (question) skip();
      else if (asking) answerLogo({ kind: "skip" });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });
</script>

{#if asking}
  <LogoPromptDialog
    logo={asking}
    {profiles}
    taken={codes}
    {busy}
    onAnswer={answerLogo}
    onNewCourier={newCourierForLogo}
    tryDisabled={tryFor({ kind: "logo", hash: asking.hash })}
    onSkipAll={() => {
      if (!logos) return;
      logos.skipAll();
      toQuestions(logos.latest);
    }}
  />
  {#if error}<p class="answer-error">{error}</p>{/if}
{:else if question?.kind === "courier"}
  <CourierQuestion
    {question}
    {couriers}
    taken={codes}
    {busy}
    {error}
    onPick={pick}
    onNewCourier={newCourier}
    tryDisabled={tryFor({ kind: "orders", order_ids: question.asked.order_ids })}
    onSkip={skip}
    onSkipAll={skipAll}
    {onAbort}
  />
{:else if question}
  <IdQuestion
    {question}
    taken={codes}
    {busy}
    {error}
    onUse={use}
    onForm={setForm}
    onNewCourier={newCourier}
    tryDisabled={question.kind === "tracking_id" ? tryFor({ kind: "orders", order_ids: [question.asked.order_id] }) : null}
    onSkip={skip}
    onSkipAll={skipAll}
    {onAbort}
  />
{:else if shopCheck}
  <ShopPrompt prompt={shopCheck.shops} {onAbort} onSkip={skipShops} onContinue={answerShops} />
{/if}

<style>
  /* An answer to the logo prompt that failed: shown over the prompt's backdrop. */
  .answer-error {
    position: fixed;
    left: 50%;
    bottom: 2rem;
    transform: translateX(-50%);
    margin: 0;
    padding: 0.5rem 1rem;
    background: var(--danger-bg);
    border: 1px solid var(--danger-border);
    border-radius: 6px;
    color: var(--danger);
    z-index: 22;
  }
</style>
