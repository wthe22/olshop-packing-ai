# The parser file: `parser.toml`

How labels are read ([D-APP-30](../decisions/app-features.md)): the couriers, the clues that name them
and the header images that are not couriers. In the data folder; see [the two files](README.md) for how
it is written, edited and checked.

## Schema

```
Root {
  schema: String // X.Y version, starts at 1.0
  couriers: List<Courier>
  courier_classifier: List<CourierClassifier>
  not_courier: NotCourier
  order_id: OrderIdForms        // optional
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
  text: List<String> // printed text that stands in for the logo
  instant_tags: List<String> // service tags of an instant-service label (GKS)
}

NotCourier {
  logos: List<String> // hashes of header images that are not a courier, e.g. a channel strip
}

OrderIdForms {
  forms: List<String> // Order ID regexes, each matched fully, tried after the built-in searches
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
instant_tags = ["GKS"]

[not_courier]
logos = []

[order_id]
forms = ['ZZ\d{10}']
```

The bundled copy holds J&T Express (`jnt`), SiCepat (`sicepat`), J&T Cargo (`jnt-cargo`), IDX (`idx`), SPX
(`spx`), Anteraja (`anteraja`), JNE (`jne`), Gojek (`gojek`, tag `GKS`) and Grab (`grab`, tags `Sameday` and `Same-day`) with the hashes,
forms and tags of [courier deduction](../labels/courier.md), and the buying channels' strips in
`not_courier`. A list field left out is empty.

A courier is added by the logo prompt's **New courier** or Settings' **Add**, after the others: its `code`
is its name in lower-case letters and digits, each run of other characters a `-` (`J&T Express` →
`j-t-express`), with `-2`, `-3`, … when another courier has it; its classifier holds its `tracking_id`
form, and none is made without one. Settings' **Change** renames it and changes its form; the code stays
([D-UI-38](../decisions/ui-screens.md)). The file keeps its comments and its spelling elsewhere.

`[order_id] forms` is written by **Add form** on the question *Which order is this page?*
([New batch](../ui/new-batch.md#the-read-questions)): a page none of the three built-in searches finds an
Order ID on takes the first token that fits a form fully ([D-APP-59](../decisions/app.md)). The bundled copy
has none. An older copy of this major version passes the table over
([D-APP-34](../decisions/versions.md)).
