# The parser file: `parser.toml`

How labels are read ([D-APP-30](../decisions/app-features.md), [D-APP-60](../decisions/app.md)): the
couriers, the clues that name them, the header images that are not couriers, the Order ID forms, the
ship-by captions and the packing-list text. In the data folder; see [the two files](README.md) for how it
is written, edited and checked. Only the layout stays in the program: the header band, the slip table,
and the sender, area and weight captions.

## Schema

```
Root {
  schema: String // X.Y version, starts at 1.0
  couriers: List<Courier>
  courier_classifier: List<CourierClassifier>
  not_courier: NotCourier
  order_id: OrderIdForms
  ship_by: ShipBy
  packing_list: PackingList
}

Courier {
  code: String // unique: lower-case letters, digits and -
  name: String // display name
}

CourierClassifier {
  courier_code: CourierCode // unique
  logos: List<String> // logo hash (XXH3-64 of the image's encoded bytes, 16 hex)
  shapes: List<String> // shape hash (XXH3-64 of the 64 x 64 appearance)
  tracking_id: Option<String> // tracking-ID regex, matched fully; none for a courier without one
  tracking_caption: Option<String> // the tracking ID is read only right after this caption
  text: List<String> // printed text that stands in for the logo
}

NotCourier {
  logos: List<String> // hashes of header images that are not a courier, e.g. a channel strip
}

OrderIdForms {
  forms: List<String> // Order ID regexes, a token anywhere matched fully, tried in order
  captioned: List<{ caption: String, form: String }> // read right after the caption, after forms
}

ShipBy {
  captions: List<String> // the ship-by date is printed right after one: dd/mm/yyyy or dd-mm-yyyy
}

PackingList {
  text: List<String> // a page that prints one is the shop's packing list
}
```

## Example

```toml
schema = "1.0"

[[couriers]]
code = "jnt"
name = "J&T Express"

[[courier_classifier]]
courier_code = "jnt"
logos = ["39b9b7b9f61d0e7f"]     # 975x377 px, the same asset in every sample file
tracking_id = 'J[XY]\d{10}'
text = ["jet.co.id"]

[[courier_classifier]]
courier_code = "jnt-cargo"
shapes = ["753ccbd14749befa"]    # masked wordmark: its bytes name nothing
tracking_id = '57\d{10}'
text = ["FastTrack"]

[[courier_classifier]]
courier_code = "gojek"
tracking_caption = "Kode Pengambilan"
tracking_id = '[A-Z]{2}\d{4}|\d{2}[A-Z]{2}'
text = ["GKS"]

[[courier_classifier]]
courier_code = "instant"
tracking_caption = "Kode Pengambilan"
tracking_id = '[A-Z]{2}\d{4}|\d{2}[A-Z]{2}'

[not_courier]
logos = []

[order_id]
forms = ['5\d{17}', 'ZZ\d{10}']
captioned = [
  { caption = "Order ID", form = '\d{18}' },
  { caption = "No. Pesanan", form = '\d{6}[0-9A-Z]{8}' },
]

[ship_by]
captions = ["In transit by", "Batas Kirim"]

[packing_list]
text = ["Packing List"]
```

The bundled copy holds J&T Express (`jnt`), SiCepat (`sicepat`), J&T Cargo (`jnt-cargo`), IDX (`idx`), SPX
(`spx`), Gojek (`gojek`), Grab (`grab`, no clue: kept for older orders), Instant (`instant`), Anteraja
(`anteraja`) and JNE (`jne`) with the hashes, forms, captions and text of
[courier deduction](../labels/courier.md), the buying channels' strips in `not_courier`, and the
`order_id`, `ship_by` and `packing_list` above. A list field left out is empty.

**Captions.** A caption is found whatever its spacing and case, followed by spaces, a colon (also the
fullwidth one) or the `-` of an empty box. The value is the token right after it; on a spaced-out page
the letters of the next tokens joined, ending where a token ends, so a longer token is never cut. A
`tracking_caption`'s ID may also be a run of its own on the caption's line, where an instant label prints
it beside the caption in large type. A courier with a `tracking_caption` needs a `tracking_id`; its
form is read nowhere else on the page. Couriers that share a caption are told apart by their `text`;
the one with no `text` takes the rest.

**Read labels** stops while `parser.toml` still holds `instant_tags`, or has no `[order_id] captioned`,
`[ship_by] captions` or `[packing_list] text`, and shows the lines to add
([D-APP-60](../decisions/app.md)). The owner edits the file; the program never does.

Every part of the file is also edited in boxes on [Parse rules](../ui/parse-rules.md)
([D-UI-40](../decisions/ui-screens.md)): a courier's name, form, caption and `text`, its logos and the
`not_courier` logos forgotten, a courier deleted unless a sort rule picks it, and each list written whole.
The file keeps its comments: a list keeps the note after each entry it still holds.

A courier is added by the logo prompt's **New courier** or the Parse rules page's **Add**, after the others: its `code`
is its name in lower-case letters and digits, each run of other characters a `-` (`J&T Express` →
`j-t-express`), with `-2`, `-3`, … when another courier has it; its classifier holds its `tracking_id`
form, and none is made without one. **Change** there renames it and changes its clues; the code stays
([D-UI-38](../decisions/ui-screens.md)). The file keeps its comments and its spelling elsewhere.

**Add form** on the question *Which order is this page?* ([New batch](../ui/new-batch.md#the-read-questions))
adds a form after those of `[order_id] forms` ([D-APP-59](../decisions/app.md)): each form is tried in
turn, the most frequent token it fits fully winning, then the collapsed text of a spaced-out page; only
then the `captioned` forms. An older copy of this major version passes the new tables over
([D-APP-34](../decisions/versions.md)).
