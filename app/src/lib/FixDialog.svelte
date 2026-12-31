<script lang="ts">
  // A problem's **Fix**, one step at a time (`fixSteps.ts`), about that finding's files and orders
  // only: each unknown logo (the logo prompt), each run of pages with no Order ID, each group of orders
  // with an unknown courier, each order with no tracking ID, the shops with no account at once, the
  // orders whose copies differ at once. An answer
  // goes into the batch at once and is saved where its question says; each one's read goes to
  // `onResult`, while the file list keeps showing the read until *Read labels*. **Skip** and *I don't
  // know* show the next step, the last one ending the fix; **Close** and Esc end it. While a label
  // profile is off, a logo, a courier and a tracking ID question offer to try those.
  import { onDestroy, onMount, untrack } from "svelte";
  import * as batch from "./api/batch";
  import { addCourier, setCourierForm, type NewCourier } from "./api/couriers";
  import { newCourierProfile, profilesOn } from "./api/parseRules";
  import * as read from "./api/read";
  import type { TryDisabled } from "./disabledTry.svelte";
  import { FixSteps, picksIn, shopsIn, type FixScope, type Step } from "./fixSteps";
  import CourierQuestion from "./CourierQuestion.svelte";
  import IdQuestion from "./IdQuestion.svelte";
  import LogoPrompt from "./LogoPrompt.svelte";
  import RepeatPicks from "./RepeatPicks.svelte";
  import ShopPrompt from "./ShopPrompt.svelte";
  import { texts } from "../texts";

  let {
    scope,
    result,
    fileNumber,
    onResult,
    onClose,
  }: {
    scope: FixScope;
    // The read as it is when the fix opens: the fixes given and the files taken off since the list's
    // read in it.
    result: batch.ReadResult;
    // The number the list gives the batch's file at a place (from 1), which a file taken off shifts.
    fileNumber: (file: number) => number;
    // An answer's read: the batch as it now is.
    onResult: (result: batch.ReadResult) => void;
    onClose: () => void;
  } = $props();

  const words = texts.findings;
  const steps = new FixSteps(
    untrack(() => scope),
    untrack(() => result),
  );
  let step = $state<Step | null>(steps.current);
  let place = $state(steps.place);
  let latest = $state(untrack(() => result));
  let couriers = $state<string[]>(untrack(() => result.couriers));
  let codes = $state<string[]>(untrack(() => result.courier_codes));
  let profiles = $state<batch.ProfileOn[]>(untrack(() => result.profiles));
  let busy = $state(false);
  let error = $state<string | null>(null);

  const stepText = $derived(step?.kind === "logo" ? words.logoStep(place.at, place.of) : words.step(place.at, place.of));

  // The step to show now; none left ends the fix.
  function show() {
    step = steps.current;
    place = steps.place;
    latest = steps.latest;
    if (step === null) close();
  }

  // An answer that comes after the fix was closed closes no other.
  let gone = false;
  onDestroy(() => (gone = true));
  const close = () => {
    if (!gone) onClose();
  };

  function take(next: batch.ReadResult) {
    couriers = next.couriers;
    codes = next.courier_codes;
    profiles = next.profiles;
    onResult(next);
  }

  // An answer about the step shown; the error, or null once the read came back.
  async function send(call: () => Promise<batch.ReadResult>, shown = true): Promise<string | null> {
    if (busy) return null;
    busy = true;
    error = null;
    let refused: string | null = null;
    try {
      const next = await call();
      take(next);
      steps.answered(next);
      show();
    } catch (e) {
      refused = String(e);
      if (shown) error = refused;
    }
    busy = false;
    return refused;
  }

  // *Skip*, *I don't know*: nothing is sent.
  function skip() {
    error = null;
    steps.skip();
    show();
  }

  function answerLogo(reply: batch.LogoAnswer) {
    const asked = step;
    if (asked?.kind !== "logo") return;
    if (reply.kind === "skip") skip();
    else void send(() => batch.answerLogo(asked.logo.hash, reply));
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
    answerLogo({ kind: "profile", ...made });
    return null;
  }

  // *Try disabled profiles* on the step shown, for the orders `asked`; none while every profile is on.
  function tryFor(asked: read.AskedOrders): TryDisabled | null {
    if (!latest.any_disabled) return null;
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
      use: (fit) => void send(() => read.useDisabled(asked, fit.courier, fit.name)),
      enable: (fit) => void send(() => read.enableDisabled(fit.courier, fit.name)),
    };
  }

  function pickCourier(name: string) {
    const asked = step;
    if (asked?.kind === "courier") void send(() => read.giveCourier(asked.asked.order_ids, name));
  }

  function use(value: string) {
    const asked = step;
    if (asked?.kind === "order_id") void send(() => read.giveOrderId(asked.asked.at, value));
    if (asked?.kind === "tracking_id") void send(() => read.giveTrackingId(asked.asked.order_id, value));
  }

  function setForm(caption: string, form: string): Promise<string | null> {
    const asked = step;
    if (asked?.kind === "order_id") return send(() => read.addOrderIdForm(asked.asked.at, caption, form), false);
    const courier = asked?.kind === "tracking_id" ? asked.asked.courier : null;
    if (asked?.kind !== "tracking_id" || !courier) return Promise.resolve(null);
    const orderId = asked.asked.order_id;
    return send(async () => {
      await setCourierForm(courier.code, caption, form, orderId);
      return read.readDraftAgain();
    }, false);
  }

  // *New courier* on a question: written into the parse rules; a courier question then picks it.
  function newCourier(edit: NewCourier): Promise<string | null> {
    const asked = step;
    return send(async () => {
      await addCourier(edit);
      if (asked?.kind === "courier") return read.giveCourier(asked.asked.order_ids, edit.name);
      return read.readDraftAgain();
    }, false);
  }

  async function saveShops(answer: batch.ShopAnswer): Promise<string | null> {
    try {
      onResult(await batch.answerShop(answer));
      close();
      return null;
    } catch (e) {
      return String(e);
    }
  }

  // A copy picked: the pick stays open for the other orders until *Close*.
  async function pickCopy(orderId: string, copy: number | null) {
    busy = true;
    error = null;
    try {
      const next = await batch.pickCopy(orderId, copy);
      onResult(next);
      steps.update(next);
      latest = next;
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  onMount(() => {
    if (step === null) onClose();
    // Esc ends the fix; a form open in a question takes the key first.
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      event.preventDefault();
      onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });
</script>

{#if step?.kind === "logo"}
  <LogoPrompt
    logo={step.logo}
    {profiles}
    taken={codes}
    {busy}
    step={stepText}
    onAnswer={answerLogo}
    onNewCourier={newCourierForLogo}
    tryDisabled={tryFor({ kind: "logo", hash: step.logo.hash })}
    endLabel={words.close}
    onEnd={onClose}
  />
  {#if error}<p class="answer-error">{error}</p>{/if}
{:else if step?.kind === "courier"}
  <CourierQuestion
    question={step}
    {couriers}
    taken={codes}
    {busy}
    {error}
    step={stepText}
    onPick={pickCourier}
    onNewCourier={newCourier}
    tryDisabled={tryFor({ kind: "orders", order_ids: step.asked.order_ids })}
    onSkip={skip}
    {onClose}
  />
{:else if step?.kind === "order_id" || step?.kind === "tracking_id"}
  <IdQuestion
    question={step}
    taken={codes}
    {busy}
    {error}
    step={stepText}
    onUse={use}
    onForm={setForm}
    onNewCourier={newCourier}
    tryDisabled={step.kind === "tracking_id" ? tryFor({ kind: "orders", order_ids: [step.asked.order_id] }) : null}
    onSkip={skip}
    {onClose}
  />
{:else if step?.kind === "shops"}
  <ShopPrompt prompt={shopsIn(scope, latest)} {onClose} onSave={saveShops} />
{:else if step?.kind === "picks"}
  <RepeatPicks repeats={picksIn(scope, latest)} {fileNumber} {busy} {error} onPick={pickCopy} {onClose} />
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
    border-radius: var(--radius);
    color: var(--danger);
    z-index: 22;
  }
</style>
