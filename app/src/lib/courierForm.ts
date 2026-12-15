// The New courier form's help with its tracking-ID form: a draft made from the tracking ID found on
// the label, and whether the form typed fits it. The back end checks the form again when it is
// written.

// The form of `token`: its letters as they are, each run of digits `\d{n}`, any other sign escaped.
// `TG0000001234` drafts `TG\d{10}`.
export function draftForm(token: string): string {
  return token.replace(/\d+|[.*+?^${}()|[\]\\]/g, (part) =>
    /\d/.test(part) ? (part.length === 1 ? "\\d" : `\\d{${part.length}}`) : `\\${part}`,
  );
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
