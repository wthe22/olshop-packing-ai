<script lang="ts">
  // What a read asks before the file list shows it, one question at a time: each unseen logo
  // (`logoPrompt.ts`), then each page with no Order ID, each order with no
  // tracking ID and each group of orders whose courier the clues do not name (`readQuestions.ts`);
  // then the accounts of the shops no account lists. `onDone` gets the read as it then is. *Abort*
  // on a question, or on the accounts, discards the read. Esc skips the question shown.
  import { onMount, untrack } from "svelte";
  import * as batch from "./api/batch";
  import { addCourier, setCourierForm, type NewCourier } from "./api/couriers";
  import { newCourierProfile, profilesOn } from "./api/parseRules";
  import * as read from "./api/read";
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
  let profiles = $state<batch.ProfileOn[]>(untrack(() => result.profiles));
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
  async function answerLogo(reply: batch.LogoAnswer) {
    if (!logos || busy) return;
    busy = true;
    error = null;
    try {
      await logos.answer(reply);
    } catch (e) {
      error = String(e);
    }
    busy = false;
    asking = logos.current;
    if (asking === null) toQuestions(logos.latest);
  }

  // *New courier* on the logo prompt: the courier and its profile written, then the logo named it.
  async function newCourierForLogo(edit: NewCourier): Promise<string | null> {
    let made;
    try {
      const rules = await addCourier(edit);
      couriers = rules.couriers.map((courier) => courier.name);
      profiles = profilesOn(rules);
      made = newCourierProfile(rules, edit.name);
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
      profiles = next.profiles;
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
    {busy}
    onAnswer={answerLogo}
    onNewCourier={newCourierForLogo}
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
    {busy}
    {error}
    onPick={pick}
    onNewCourier={newCourier}
    onSkip={skip}
    onSkipAll={skipAll}
    {onAbort}
  />
{:else if question}
  <IdQuestion
    {question}
    {busy}
    {error}
    onUse={use}
    onForm={setForm}
    onNewCourier={newCourier}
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
