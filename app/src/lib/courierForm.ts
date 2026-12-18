// The New courier form's help: its ID drafted from its name and checked, and its tracking-ID form
// drafted from the tracking ID found on the label, with whether the form typed fits it. The back end
// checks both again when it is written.

// The ID of a courier named `name`: its letters and digits in lower case, any other run of signs a
// `-`; `-2`, `-3`, … added while another courier (`taken`) has it. `J&T Express` drafts `j-t-express`.
export function draftCode(name: string, taken: readonly string[]): string {
  const base = name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
  if (base === "" || !taken.includes(base)) return base;
  let n = 2;
  while (taken.includes(`${base}-${n}`)) n += 1;
  return `${base}-${n}`;
}

// What is wrong with the ID typed: a sign the file does not take, or another courier's; null when it
// is free (an empty one is wrong too, but says nothing until it is typed).
export function codeFault(code: string, taken: readonly string[]): "signs" | "taken" | null {
  if (!/^[a-z0-9-]*$/.test(code)) return "signs";
  return taken.includes(code) ? "taken" : null;
}

// The form of `token`, for the owner to put right: each run of letters and digits keeps the letters
// it starts with, counts the digits that follow `\d{n}`, then what is left as letters `[A-Z]{n}` or
// letters and digits `[0-9A-Z]{n}`, since that part differs from one ID to the next; any other sign
// is escaped. `TG0000001234` drafts `TG\d{10}`, `SPXID00000000001A` `SPXID\d{11}[A-Z]` and
// `260000ABCD1EFG` `\d{6}[0-9A-Z]{8}`.
export function draftForm(token: string): string {
  return token.replace(/[A-Za-z0-9]+|[.*+?^${}()|[\]\\]/g, (part) =>
    /^[A-Za-z0-9]+$/.test(part) ? draftRun(part) : `\\${part}`,
  );
}

// A count after a class: none for one.
const times = (n: number) => (n === 1 ? "" : `{${n}}`);

function draftRun(run: string): string {
  const [, letters, digits, rest] = /^([A-Za-z]*)(\d*)(.*)$/.exec(run) ?? ["", run, "", ""];
  if (digits === "") return run;
  const lower = /[a-z]/.test(rest);
  const kind = /^[A-Za-z]*$/.test(rest) ? (lower ? "[A-Za-z]" : "[A-Z]") : lower ? "[0-9A-Za-z]" : "[0-9A-Z]";
  return `${letters}\\d${times(digits.length)}${rest === "" ? "" : kind + times(rest.length)}`;
}

// Whether the whole of `token` fits `form`; null when `form` is no regex. Unicode mode refuses
// what the back end refuses, such as `\d{10` with its brace left open.
export function fits(form: string, token: string): boolean | null {
  try {
    return new RegExp(`^(?:${form})$`, "u").test(token);
  } catch {
    return null;
  }
}
