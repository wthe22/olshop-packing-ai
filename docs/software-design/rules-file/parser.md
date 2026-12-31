# The parser file: `parser.toml`

How labels are read ([D-APP-30](../decisions/app-features.md), [D-APP-60](../decisions/app.md),
[D-APP-62](../decisions/app.md), [D-APP-64](../decisions/app.md)): the couriers, the label profiles that name them, the header images
that are not couriers, the Order ID and ship-by rules, and the packing-list text. In the data folder; see
[the two files](README.md) for how it is written, edited and checked. Only the layout stays in the
program: the header band, the slip table, and the sender, area and weight captions.

## Schema

```
Root {
  schema: String // X.Y version, 2.0 since v0.10.0-alpha.16
  couriers: List<Courier>
  label_profile: List<LabelProfile>
  not_courier: NotCourier
  order_id: List<IdRule> // tried in order
  ship_by: List<ShipByRule> // tried in order
  packing_list: PackingList
}

Courier {
  code: String // unique: lower-case letters, digits and -
  name: String // display name
}

LabelProfile {
  name: String // unique among its courier's profiles, whatever its case; the first is "Default"
  courier_code: CourierCode
  logos: List<Logo>
  tracking_id: List<IdRule> // tried in order
  keywords: List<String> // words on the label that name it, each matched whole and as written
  enabled: bool // default true; false: read as if the profile were not written
}

Logo {
  hash: String // XXH3-64 of the image's bytes or, for a masked logo, of its 64 x 64 appearance; 16 hex
  description: Option<String>
}

IdRule {
  caption: Option<String> // read only right after it; none: a token anywhere the pattern fits whole
  pattern: String // regex, matched fully
  description: Option<String>
}

ShipByRule {
  caption: String // the date right after it
  format: String // strptime: %d/%m/%Y
  description: Option<String>
}

NotCourier {
  logos: List<Logo> // header images that are not a courier, e.g. a channel strip
}

PackingList {
  text: List<String> // a line of its own on a page with no header image, receiver or sender
}
```

A `description` is the owner's own note: the program keeps it and reads nothing in it. A list left out is
empty.

## Example

```toml
schema = "2.0"

[[couriers]]
code = "jnt-express"
name = "J&T Express"

[[label_profile]]
name = "Default"
courier_code = "jnt-express"
logos = [{ hash = "39b9b7b9f61d0e7f", description = "975x377 px" }]
tracking_id = [{ pattern = 'J[XY]\d{10}' }]
keywords = ["jet.co.id"]

[[label_profile]]
name = "Default"
courier_code = "jnt-cargo"
logos = [{ hash = "753ccbd14749befa", description = "masked wordmark, by its appearance" }]
tracking_id = [{ pattern = '57\d{10}' }]

[[label_profile]]
name = "Default"
courier_code = "gojek"
tracking_id = [{ caption = "Kode Pengambilan", pattern = '[A-Z]{2}\d{4}|\d{2}[A-Z]{2}' }]
keywords = ["GKS"]

[[label_profile]]
name = "Test"
courier_code = "jnt-express"
tracking_id = [{ pattern = 'JZ\d{10}' }]
enabled = false

[not_courier]
logos = [{ hash = "07fea99cbec66ae7", description = "Shopee wordmark" }]

[[order_id]]
pattern = '5\d{17}'

[[order_id]]
caption = "No. Pesanan"
pattern = '\d{6}[0-9A-Z]{8}'
description = "the Shopee style"

[[ship_by]]
caption = "In transit by"
format = "%d/%m/%Y"

[packing_list]
text = ["Packing List"]
```

The bundled copy holds the couriers J&T Express, SiCepat, J&T Cargo, IDX, SPX, Gojek, Grab (no profile:
kept for older orders), Instant, Anteraja and JNE, a profile for each but Grab with the hashes, patterns,
captions and keywords of [courier deduction](../labels/courier.md), the buying channels' strips in
`not_courier`, three `order_id` rules, two `ship_by` rules and `packing_list`.

**Profiles.** A label profile is one label layout of a courier; a courier may have several, and a profile
names its courier. A page is named by a profile when one of its logos is on the page and one of its
tracking IDs fits, or when its tracking ID is read after its caption ([courier](../labels/courier.md)). A
logo's hash is matched against both the image's bytes and its appearance, so a masked logo whose bytes
name nothing is written like any other. A profile with `enabled = false` is read as if it were not
written: it names nothing, its logos are asked about again, and a hash or keyword it shares with another
courier's profile is no conflict.

**Rules in order.** `order_id`, `ship_by` and a profile's `tracking_id` are tried top to bottom, the
first that reads a value winning. Without a caption, an ID rule's pattern is matched against each token
of the label, the most frequent fitting one winning, then against the collapsed text of a spaced-out
page; with one, it reads the ID right after the caption.

**The label part.** Every rule is matched in a page's label part only: the page without the slip's
product rows and the buyer's message, where the seller and the buyer may print any word
([reading](../labels/reading.md#the-label-part), [D-LABEL-35](../decisions/label.md)). A keyword is
found whole and as written: a letter, digit, `-` or `_` beside it makes it another word (`GKS` is not in
`GKS-01`), a dot does not (`jet.co.id` in `www.jet.co.id`).

**Ship-by formats** are written as strptime writes them: `%d` the day, `%m` the month, `%Y` the year of
four digits, `%y` of two; the date is read with the format directly, and no digit may follow it. A format
that does not read a whole date is refused.

**Checks.** No rule can stop the program or read something else than meant ([D-APP-62](../decisions/app.md)).
A pattern that is not a regex, or that also matches empty text (it would match every word), is refused; so are
an empty or too long caption, a profile name given twice to one courier, a `courier_code` that names no courier, and a
logo hash or keyword given to profiles of two couriers that are on, or to a profile and `[not_courier]`,
each at its second place. Every refusal names its line.

**Captions.** A caption is found whatever its spacing and case, followed by spaces, a colon (also the
fullwidth one) or the `-` of an empty box. The value is the token right after it; on a spaced-out page
the letters of the next tokens joined, ending where a token ends, so a longer token is never cut. A
tracking ID after a caption may also be a run of its own on the caption's line, where an instant label
prints it beside the caption in large type; it is read nowhere else on the page. Profiles that share a
caption are told apart by their `keywords`; the one with none takes the rest.

**Versions.** A file of 2.x is read whatever its minor: a key or table this copy does not know is passed
over ([D-APP-34](../decisions/versions.md)), and an edit on the Parse rules page keeps it where it is. A
file of 1.x (v0.10.0-alpha.15 and older) is migrated, asked first at start with the dates of an older
schema ([start](../ui/start.md#older-dates), [D-APP-64](../decisions/app.md)): the old file is kept beside it
as `parser 1.0.toml`, each `[[courier_classifier]]` becomes a `[[label_profile]]` named *Default*, and
the bundled rules stand in for what an older file lacks. Read-only, it is read as its 2.0 form in memory.

Every part of the file is also edited on [Parse rules](../ui/parse-rules.md)
([D-UI-40](../decisions/ui-screens.md)): a courier renamed, added alone, or deleted with its profiles
unless a sort rule picks it; a profile added, changed, switched off or deleted; its logos
and the `not_courier` logos written whole by their hash, so one is added, moved or forgotten
([D-UI-46](../decisions/ui-screens.md)); each list written whole. A hash is 16 characters of 0–9 and a–f,
written in small letters; one listed twice in a list is refused. The file keeps its comments, its
spelling and the keys this copy does not know: a row sent back writes into the entry it was read from.

A courier is added by a read question's **New courier** or the Parse rules page's **+ New courier**,
after the others, under the `code` the owner gives it: the form drafts it from the name, in lower-case
letters and digits, each run of other characters a `-` (`J&T Express` → `j-t-express`), with `-2`, `-3`, …
when another courier has it; one that is not lower-case letters, digits and `-`, or that another courier
has, is refused. It never changes after: saved orders and sort rules name the courier by it. A read
question's courier comes with a profile named *Default* holding the tracking-ID pattern typed
([D-UI-38](../decisions/ui-screens.md)); the Parse rules page's comes alone, its profiles added after
([D-UI-48](../decisions/ui-screens.md)).
The tracking-ID question's **Save** writes the courier's first profile that is on (a courier with none gets
one, *Default*): its `tracking_id` rule with the same `caption` (letters only, any case) gets the pattern;
with none, the rule is added, with no caption first, else last. The logo question's button for a courier
with no profile at all writes its profile *Default* with that logo and no tracking ID. **Move to** on Parse
rules moves a logo, its description with it, from the list that holds it to another profile's `logos` or
to `not_courier.logos` ([D-UI-53](../decisions/ui-screens.md)). **Enable**
after **Try disabled profiles** on a read's question sets a profile's `enabled = true`
([D-APP-65](../decisions/app.md)).

**Add pattern** on the question *What is the Order ID of this page?* ([New batch](../ui/new-batch.md#the-read-questions))
adds an `[[order_id]]` rule with the *Text before* typed as its `caption`: with none, after the last rule
without a caption, else last; a rule with the same caption and pattern is not added twice
([D-APP-59](../decisions/app.md), [D-UI-53](../decisions/ui-screens.md)).
