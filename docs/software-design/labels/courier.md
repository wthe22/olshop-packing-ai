# Courier deduction

The label is read for two clues and the courier is named **only when the two agree** (the owner's rule,
[D-LABEL-2](../decisions/label.md)): one clue alone can be wrong, so a wrong name would need two marks of
the label to be wrong in the same way. The clues are the owner's data: the label profiles
(`label_profile`, one label layout of a courier each) and `not_courier` of `parser.toml`; a profile that
is off is read as if it were not written ([D-APP-62](../decisions/app.md)) ([rules file](../rules-file/parser.md)).
A label no profile that is on names can be tried with each one that is off, alone, on the owner's
**Try disabled profiles** ([D-APP-65](../decisions/app.md), [New batch](../ui/new-batch.md#try-disabled-profiles)): a
profile matches when it names the label's courier as it would if it were on.

1. **The logo** — the main clue. Every label prints the courier's logo as an embedded image. The
   **candidates** are the images whose whole box lies in the page's **top 40 pt**
   ([D-LABEL-9](../decisions/label.md)): on all six sample styles those are exactly the courier's logo and
   the buying channel's strip, while the page-wide frame (134–418 pt), the slip's footer strip (39–62, or
   104–124 on an instant label) and the barcodes and the QR (173–224, 330–373) fall outside. A candidate's
   **encoded bytes** (PDFium's `FPDFImageObj_GetImageDataRaw`, not the decoded pixels) are hashed with
   XXH3-64 (seed 0) and looked up in the profiles' `logos`; a hash in `not_courier.logos` is not a logo. Measured stable
   across every sample export: J&T Express `39b9b7b9f61d0e7f`, SiCepat `cf33ed60daa291b1`, iD Express (IDX)
   `9131c1f94ad363d4`, SPX `4583097ef370a670` (and `7f0d33c143e2ab14` on its `No. Resi` layout, `bcd088663588a246` a third export, the `REGULAR SERVICE` badge
   `c622a9c866f1abf4` on its regular layout, [D-LABEL-25](../decisions/label.md)), Anteraja `556e376839c5805d` (354×142, one sample page), JNE `84bbaa262c855a7e` (640×358, one sample page). The
   buying channels' strips are in the bundled `not_courier.logos`: `tokopedia | Shop` `6c1340227db55be4`,
   `tokopedia | TikTok` `c2230c3c5d8c560d`, the Shopee wordmark `07fea99cbec66ae7`, `TikTok Shop`
   `f2cf7019646c955b`, `tokopedia PLUS` `330b79a3b29d4646`. About 0.5 µs a page.
2. **A masked logo by its appearance** ([D-LABEL-6](../decisions/label.md)). A courier can print its logo as
   an image whose shape is a `/SMask` over one flat colour (J&T Cargo: 331 bytes for 680×156), re-rastered
   between exports (680×156, 683×157), so its bytes name nothing. For a candidate whose bytes are in
   neither list, the app hashes its **appearance**: the image as PDFium renders it (straight RGBA, the
   `/SMask` as alpha) composited onto white; scaled to fit 64 × 64 with a Lanczos (a = 3) filter in `f64`
   and pasted centred on a white canvas; a pixel is ink when its luma
   (`(r·19595 + g·38470 + b·7471 + 32768) >> 16`) is below 200; the 64 × 64 bits packed 8 to a byte, most
   significant first (512 bytes), hashed with XXH3-64 and looked up in the same `logos`: a logo's hash is
   matched against both ([D-APP-62](../decisions/app.md)). J&T Cargo's two rasters
   both give `753ccbd14749befa`. The decode is paid only where the bytes matched nothing (about 1 page in 600).
3. **The tracking-ID form** ([business-process 02](../../business-process/02-data-sources.md)): `JY` or
   `JX` + 10 digits → J&T Express; `00` + 10 digits → SiCepat; `57` + 10 digits → J&T Cargo; `TKP` + 10
   digits → IDX; `SPXID` + 11 digits + a capital letter → SPX (the letter is part of the ID and differs per
   order; one layout prints it on the line under `Resi:`, so only the ID printed whole along the edges
   names it); `CM` + 11 digits → SPX too (the regular layout, whose logo is its badge,
   [D-LABEL-25](../decisions/label.md)); `TSA-` + 11 digits → Anteraja (one sample page); `TG` + 10 digits → JNE (one sample page). The form must match a token, or a match in the
   whitespace-collapsed text, **fully**, never there a piece of the page's Order ID, nor a match that
   starts with a digit right after another (a short form fits the end of a longer number); it need not
   be repeated (the boxed layouts print it once). The forms
   are the profiles' `tracking_id` patterns: a form the platform adds is a line of `parser.toml`, not a
   program change.
4. **Named only when the two agree.** The form gives the *candidate* couriers; the courier is named when the
   logo's profile (by its bytes, else by its appearance) names a courier among them. A logo whose courier and form
   disagree, a logo with no form, a form with no logo, two logos naming two couriers, or neither → no name:
   `courier` stays empty and a problem lists the orders, saying which couriers the logos name (both when
   they disagree, [D-UI-51](../decisions/ui-screens.md)) and which the form fits. A page with **no header image at all** (only made-up test labels) is named by
   a lettered form that fits one courier (`JY`, `TKP`, `SPXID`), never by a bare-number form (`00`, `57`)
   ([D-LABEL-11](../decisions/label.md)).
5. **A keyword** (`keywords`: `jet.co.id`, `FastTrack`) stands in for the logo only where no candidate
   image can be read at all. It is found whole and as written in the label part
   ([D-LABEL-35](../decisions/label.md)): `GKS` is not in a product's `GKS-01`. J&T Cargo prints `FastTrack` in its header strip; SiCepat and IDX print no name.
6. **The service tag is not used** on a normal label (the owner: it is weak for some couriers). The
   measured tags stay in [business-process 02](../../business-process/02-data-sources.md).
7. **An instant-service label is named by its caption** ([D-APP-60](../decisions/app.md)). The platform's
   *Instant / Same Day* label ([business-process 02](../../business-process/02-data-sources.md)) is the only
   style with no courier logo and no tracking ID. Its pickup code, printed after the caption
   `Kode Pengambilan`, is the tracking ID (a profile's `tracking_id` rule with that `caption`), and the
   caption names the courier: Gojek when the label prints `GKS` (its profile's `keywords`), every other instant label
   **Instant**. Grab stays a courier with no clue, for older orders. Its header images are the buying
   channel's strips and are **never asked about**: a strip named as a courier would leave every instant
   label of that channel unnamed. A real courier logo on an instant label that names another courier
   gives the courier question ([New batch](../ui/new-batch.md#the-read-questions)). There is no tag
   question.
8. **The Shopee-style label carries both clues**: the small red `SPX` wordmark (68×27, masked, bytes
   `4583097ef370a670`, or `7f0d33c143e2ab14` on the `No. Resi` layout) and `SPXID` + 11 digits + a letter,
   which no other courier uses
   ([D-LABEL-5](../decisions/label.md)).

## The logo prompt, and what is remembered

A candidate whose hash is in no list is asked of the owner once, before the plan: a courier, **Not a
courier** (a channel strip), or **I don't know** ([New batch › The logo prompt](../ui/new-batch.md#the-logo-prompt)).
A label profile's answer appends the hash to that profile's `logos`; *Not a courier* appends it to
`not_courier.logos`; comments and order of the file are kept ([D-LABEL-4](../decisions/label.md),
[D-LABEL-10](../decisions/label.md)). The same image is never asked about again.

## The clue that named it

A saved order does not record the clue that named its courier ([D-LABEL-29](../decisions/label.md)). To trace a courier named wrong, the page is read again from the stored
input, and the clue it gives (`logo`, `shape`, `text`, `form` for a page with no header image, `caption`, or
`none`, with the hash, text or caption and the tracking-ID form that agreed) explains it. Search does not show it.
