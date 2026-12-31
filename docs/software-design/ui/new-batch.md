# New batch

Choose the label files of this batch, then read them. The sort rule is chosen on the [Sort](sort.md#the-sort-rule) screen.

```
┌────────────────────────────────────────────────────────────────────────────────────────────┐
│  Wed, 7 Oct 2026 (today)                                                                   │
│  New batch 3                                                            [Cancel]           │
│  ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐           │
│     Drop input PDFs here, or  [Add files]                                                  │
│  └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘           │
│  1  10-07_11-02-10_Shipping label+Packing slip_1.pdf 200 pages downloaded 11:02 [Open] [×] │
│  2  10-07_11-02-21_Shipping label+Packing slip_2.pdf  57 pages downloaded 11:02 [Open] [×] │
│  3  labels (1).pdf  Same file as file 2 ▸          57 pages downloaded 11:02    [Open] [×] │
│  1 file cannot be read. Remove it to read the labels.                                      │
│  3 files · 314 pages                      [ ] Check the 7 dates before  [ Read labels ]    │
└────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The open date** stands over the bar as on the Day screen, with *today*, or how long ago it is as a
  warning, *⚠ 2 days ago* in amber: the batch is saved into it ([D-UI-15](../decisions/ui.md)). The Sort screen shows it the same way.
- **Add files** opens the Windows file dialog (several files at once, in the folder used last). Dropping
  files onto the window does the same.
- Each listed file shows its page count and *downloaded* with its modify time; its SHA-256 is taken at once
  ([02 Read](../workflow/02-read.md#3-choose-the-files)). One file is listed once, by its path or by its name and bytes, and nothing is said. A
  dropped file that is no PDF is not listed: *Not a PDF, not added: notes.txt* under the list.
- **A file that cannot be read** is marked in red as soon as it is added, the mark opening what to do
  ([D-APP-59](../decisions/app.md)): *Not a PDF*, *Password protected*, *Damaged PDF*, *Same file as file 2*
  (the same bytes under another name) or *Used in batch 2* (an input of a live batch of this date; on an
  amend's selection page the batch being redone is never named so). A line under the list counts them, *1
  file cannot be read. Remove it to read the labels.*, and **Read labels** is grey, its tooltip saying
  why. **×** takes a file off the list, and with it only what was about that file
  ([D-UI-33](../decisions/ui-screens.md)); while the labels are read it is grey (*Files cannot be removed while
  the labels are being read*).
- **Open** on a file's row shows the file in the app's own viewer at its first page
  ([D-UI-26](../decisions/ui-screens.md#d-ui-26--open-shows-a-pdf-in-the-app-with-open-to-the-pcs-viewer)),
  titled with its name; the viewer's **Open with default app** opens it in the PC's PDF viewer. Closing
  the viewer leaves the screen as it was: the list, the read, its findings, any line opened. **Open**
  works at any time: while the labels are read, on a file added and not read, on a file marked, on a
  file whose line is struck. A file gone from disk since it was added: the error line names it, and
  nothing else changes.
- Files are listed and read in the order they were added; the files of one drop or one choice go in by
  file name (= download time and part number). **Read labels** needs at least one file.
- **Check the 7 dates before**, a tick beside **Read labels**, off for each new batch and each amend:
  ticked, the read also looks for the batch's orders on the 7 dates before once every page is read
  ([Check: the dates before](duplicates.md#check-the-dates-before),
  [D-UI-47](../decisions/ui-screens.md)), *Checking the 7 dates before* in the progress' place. Orders
  found keep the batch here until **Continue**; a check that fails keeps it here with why.
- **The read never stops to ask** ([D-UI-49](../decisions/ui-screens.md)). With nothing found the
  Sort screen opens. With a problem, a warning or an order found on the 7 dates before, the batch stays
  here with its findings under the list ([After the read](#after-the-read)).
- **Read labels** can always be pressed while files are listed and none is marked: it reads again, the
  files with problems first ([Reading](#reading)).
- **The batch is for the date on screen**, whatever date Search or Reminders opened since.
- **Another date in the panel, or closing the window**, asks first while files are listed: "Discard the batch being
  prepared?". A read still running stops. A PDF added while labels are read is not in the batch: the list stays, the
  file saying *Not read*, also when the read ends before the file was looked at.
- **Cancel** leaves the batch and returns to the Day screen, with the same question while files are listed; **Back** on the Sort screen returns here
  with the files still listed (plan changes are lost by a new read).

## The amend's file list

**Back** on an amend's Sort screen opens this page, titled *Amend batch 2*, so the batch's files can change:

- The batch's own inputs are listed first, from the date folder, in `day.toml`'s order, then what the owner added.
- **Add files** and a drop add any PDF on the PC; **×** takes a file off, and its orders stay unsaved for a
  later batch ([D-APP-19](../decisions/app-features.md)).
- **Read labels** reads the list as an amend and opens the Sort screen again. **Cancel** asks, returns to the Day
  screen and writes nothing.

## Reading

The screen stays as it is while the labels are read ([D-UI-18](../decisions/ui-screens.md)): the drop
area and the file list stay in place, and the progress bar stands under the list.

```
│  1  10-07_11-02-10_Shipping label+Packing slip_1.pdf 200 pages downloaded 11:02 [Open] [×] │
│  2  10-07_11-02-21_Shipping label+Packing slip_2.pdf  57 pages downloaded 11:02 [Open] [×] │
│  Reading labels: page 143 of 257 (file 1 of 2)                                             │
│  ███████████████████████████████████████░░░░░░░░░░░░░░░░░░░░░░░░░         [Cancel]         │
```

**Cancel** stops reading; nothing is written, and a read that stood before stays as it was. A page the app
cannot read never stops the read: it is a problem or a warning ([D-APP-59](../decisions/app.md)).

**Reading again.** Once a read stands, **Read labels** reads every file from the start again, with the
rules as they now are: first the files with problems, in list order, then the rest. As soon as the files
with problems are read, their marks and the cards show what they hold now, and the other files say
*Reading* until they are read too. The progress line says which part it is in: *Reading the files with
problems: page 12 of 57*, then *Reading the other files: page 80 of 257*. What was given for this batch
(a value typed, a courier picked, a copy picked) is kept for the same files; a file taken off takes its
values with it.

A mistake in `parser.toml` or `config.toml` stops a read before the first page, with a card under the
list:

```
│  ┌──────────────────────────────────────────────────────────────────────────────────┐  │
│  │ parser.toml has a mistake                                              [Show]    │  │
│  │ Line 7  forms = [                                                                │  │
│  │ unclosed array. Fix this line, then read again.                                  │  │
│  └──────────────────────────────────────────────────────────────────────────────────┘  │
```

**Show** opens the folder with the file selected.

A `parser.toml` of 1.x (v0.10.0-alpha.15 and older) is read as its 2.0 form until the start migrates it
([D-APP-64](../decisions/app.md), [start](start.md#older-dates)); one whose 2.0 form fails a check stops the
read the same way, saying that `parser.toml` 1.0 could not be migrated and why.

## After the read

A read with a problem or a warning stays on the file list ([D-UI-49](../decisions/ui-screens.md)), so the
owner sees which file it is about before going on, and so does one whose tick found orders saved on the 7
dates before, an amend's too: **Continue** opens the Sort screen, or **Ignore and continue** while a problem
is left. Once the batch waits it waits for the press, also after **×** took off the file that held every
finding. The files keep the order they were added in. Each file shows, at one place for the whole list, the
marks of its findings (**P1** a problem, red; **W2** a warning, amber), or *OK* when it has none. Under the
list stand the **Problems** card, the **Warnings** card and **Check** of the 7 dates before:

```
│   1  10-07_11-02-10_Shipping label+Packing slip_1.pdf  W1 W2        200 pages  downloaded 11:02 [Open] [×] │
│   2  10-07_11-02-21_Shipping label+Packing slip_2.pdf  P1 W1 W2 W3   57 pages  …                [Open] [×] │
│   3  10-07_11-05-40_Shipping label+Packing slip_3.pdf  OK            57 pages  …                [Open] [×] │
│  ┌ Problems ────────────────────────────────────────────────────────────────────────────────────────────┐  │
│  │ P1  2 pages with no Order ID ▸            [Fix]                  2 10-07_…slip_2.pdf                 │  │
│  └──────────────────────────────────────────────────────────────────────────────────────────────────────┘  │
│  ┌ Warnings ────────────────────────────────────────────────────────────────────────────────────────────┐  │
│  │ W1  3 orders with no packing list ▸                              1 …_1.pdf  2 …_2.pdf                │  │
│  │ W2  1 order repeated: the copy in file 2 left out ▸              1 …_1.pdf  2 …_2.pdf                │  │
│  │ W3  1 page left out ▸                                            2 10-07_…slip_2.pdf                 │  │
│  └──────────────────────────────────────────────────────────────────────────────────────────────────────┘  │
│  3 files · 314 pages             [ ] Check the 7 dates before  [Ignore and continue] [Read labels]         │
```

- **A finding is one kind for one set of files.** A problem about one file is a finding per file, as its
  **Fix** asks about that file only. A warning about one file is one finding per kind: it names every file
  that has it, in reading order, counts them all (*3 orders with no packing list*) and its table lists
  every file's orders and pages, file by file. Repeated orders are a finding per set of files: the orders
  exactly those files share. Problems are numbered P1, P2 …, warnings W1, W2 …, each in the order of the
  first file they name, then by kind; the numbers start again at each read.
- **A line** holds the mark, the words with ▸, **Fix** on a problem (at one place on every line), then the
  file tags: the file's number and whole name, cut in the middle only where there is no room. ▸ (closed
  at first) opens the table of its pages and orders: the file, the pages, the Order ID, and what more is
  known, such as the clues or the totals; repeated orders open the copies' table of
  [Repeated orders](duplicates.md#after-the-read). The pages of a line (*p. 3–5*) open its file in the
  app's viewer at their first page, as **Open** does, a struck line's too.
- **Repeated orders' words** name the files whose copies are left out: *1 order repeated: the copy in
  file 2 left out*, *2 orders repeated: the copies in file 6 left out*, *1 order repeated: the copies in
  files 6 and 7 left out*. Files that hold only orders all of them hold say *All 6 orders repeated: the
  copies in file 5 left out*, without *All* for one order.
- **Hovering** a finding lights its files; hovering a file lights its findings. A press on a mark beside a
  file scrolls to its finding's line.
- **A problem has a Fix; a warning needs none.** **Fix** asks about that finding only: its own files'
  pages, logos, orders and shops. The problems, in this order:

  | Line | Fix opens |
  |---|---|
  | *orders with an unknown logo* | [The logo prompt](#the-logo-prompt), a logo at a time |
  | *pages with no Order ID* | [The Order ID question](#the-read-questions), a page at a time |
  | *orders with an unknown courier* (no clue names it, or two do) | [The courier question](#the-read-questions), a group at a time |
  | *orders with no tracking ID* | [The tracking-ID question](#the-read-questions), an order at a time |
  | *orders from a shop with no account* | [The shop prompt](#the-shop-prompt), every shop at once |
  | *orders whose copies differ* | [The pick](#the-pick) of the copy to save |

  The warnings: pages left out (not a label, another order's page), packing list pages left out, orders
  with a page that is not a label (a packing list whose heading no rule names), orders with no delivery area,
  orders with no ship-by date, values entered by hand, no packing list, the packing list on the next
  page, a packing list total that does not add up, repeated orders, orders saved earlier today left out
  ([outcomes](../workflow/outcomes.md#done-reading)).
- **A fix waits for Read labels.** What a fix gives is saved at once, where its question says (Parse
  rules, Shops, or this batch only), but the list does not change: the line says *1 fixed*. Going on needs no
  new read.
- **A change of the list keeps every mark and number.** After **×** or a file added, every finding keeps
  its mark and every file its number until **Read labels**. **Fix** and **Check** work at any time on what
  was read; only going on needs every listed file read.
- **A file added** is not in the batch and changes no finding. It gets the next unused number and says
  *Not read*; a line under the list says *1 file is not read yet. Press Read labels to continue.*,
  **Continue** or **Ignore and continue** is grey (*Press Read labels first*), and **Read labels** is the
  main button. **×** on that file brings them back.
- **× on a file of the read** takes it out of the batch: its pages, what was given on them and the copies
  picked in it go, and the batch is worked out again from the pages already read, no file read again.
  Each line then says what is left of it in the batch as it now is, matched by what it is about (its
  orders, or its pages), the tag of the file taken off crossed out and that file's rows struck in its
  table:

  | Line | What is left after × |
  |---|---|
  | A kind about one file (a page left out, no packing list …) | What its files still listed hold |
  | Repeated orders | The orders still in two of its files listed, the copies left out as the batch now keeps them: a kept copy in the file taken off moves to the next file |
  | Orders whose copies differ | The orders whose copies still differ; its **Fix** asks about those only |

  For example, three files read (file 1: orders a, b, c; file 2: a, b, c; file 3: c, d):

  | | W1 | W2 |
  |---|---|---|
  | Read | *1 order repeated: the copies in files 2 and 3 left out* | *All 3 orders repeated: the copies in file 2 left out* |
  | × file 1 | *1 order repeated: the copy in file 3 left out* | solved |
  | × file 3 | *1 order repeated: the copy in file 2 left out* | as read |

  The last file of the read taken off leaves nothing to go on with: going on is grey until a file is read.
- **Solved.** A line with nothing left, or one a Fix put all of right, is solved. It stays until the next
  read: grey, its mark struck beside the files and on its line, its words struck, no **Fix**. A Fix keeps
  the line's count and adds *1 fixed*. **Read labels** gives a fresh read: the files numbered
  1 … n, the findings numbered again, nothing struck.
- **Ignore and continue**, while a problem is left unsolved, opens the Sort screen with the batch as it is,
  every fix given so far in it: what is left stays as it was read (a page left out, an order with no
  courier or no tracking ID, under **No account**, or the first copy kept), and the Sort screen lists it as
  ignored. With none left, **Continue** stands in its place.
- The Sort screen, which has no file list, shows the same lines with their marks and file tags, without
  **Fix** and with the pages as plain text: the problems as *Problems ignored*, then the **Warnings**
  card ([Sort](sort.md)).

## The logo prompt

A header image the app has never seen is a problem, *orders with an unknown logo*; its **Fix** asks about
each such image, one at a time, the count saying which of how many (*Logo 1 of 3*). Only images in the
page's top 40 pt are asked about ([D-LABEL-9](../decisions/label.md)), so the frame, the barcodes and the
QR never are. It is laid out as [the read questions](#the-read-questions) are: the label page on the
left; on the right the image as printed, how many pages carry it, the answers, and the foot:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  Which courier uses this logo?                                                         │
│  ┌────────────┐   [ SICEPAT EKSPRES ]   4 pages · 4 orders                             │
│  │  (the      │   [J&T Express] [SiCepat] [SPX · Default] [SPX · Hemat] [IDX] [JNE]    │
│  │   label    │   [New courier] [Not a courier]                                        │
│  │   page)    │                                                                        │
│  │            │   ─────────────────────────────────────────────────────────────────    │
│  └────────────┘   [I don't know]             Logo 1 of 3                   [Close]     │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- The couriers' buttons wrap on lines of their own, **New courier** and **Not a courier** on the line
  under them, so a long list never mixes them; the foot is the questions' (**I don't know** where they
  have **Skip**, the count, **Close**).
- The label page is the whole page the image (or tag) is on, so the owner sees whose label it is
  ([D-APP-53](../decisions/date-files.md)), with a box drawn round the image asked about
  ([D-UI-51](../decisions/ui-screens.md)); an image an answer's read brings up is drawn as the first
  read's are. The [Check data](check-data.md) page asks with the same prompt, *Skip all* in place of
  **Close** and no count.
- **A label profile's button** (the profiles of `parser.toml` that are on, each courier's together and A–Z: the courier's name
  alone when it has one profile that is on, else the courier and the profile, *SPX · Hemat*) names those
  orders with its courier at once, and the hash is added to that profile's `logos`
  ([D-LABEL-10](../decisions/label.md), [D-APP-62](../decisions/app.md), [D-APP-64](../decisions/app.md)): it
  is never asked about again. A courier with no label profile at all (made by **New courier** with no
  tracking ID) has its button too, by its name: pressing it makes its profile *Default*, with that logo
  and no tracking ID ([D-UI-53](../decisions/ui-screens.md)).
- **New courier** puts the courier form in place of the buttons, the label page still beside it
  ([D-UI-38](../decisions/ui-screens.md)):

  ```
  ┌────────────────────────────────────────────────────────────────────────────────────────┐
  │  Which courier uses this logo?                                                         │
  │    [ JNE ]                                              1 page · 1 order               │
  │    Name         [JNE                                  ]                                │
  │    Courier ID   [jne                                  ]                                │
  │                 Saved orders and sort rules use this ID for the courier. It cannot be  │
  │                 changed later.                                                         │
  │    Tracking ID  [TG\d{10}                             ]                                │
  │    pattern      Matches TG0000001234 on this label                                     │
  │    [Add] [Back]                                                                        │
  └────────────────────────────────────────────────────────────────────────────────────────┘
  ```

  *Courier ID* is drafted from the name as it is typed, as on [Parse rules](parse-rules.md#the-courier-form),
  and said wrong while another courier has it ([D-UI-48](../decisions/ui-screens.md)).
  *Pattern* is a regex that matches the whole tracking ID, drafted from the token of the page most like a
  tracking ID (the one printed most often with eight digits or more in a row, not the order ID): the
  letters an ID starts with as they are, its digits after them `\d{n}`, then what is left, which differs
  from one ID to the next, as letters `[A-Z]{n}` or letters and digits `[0-9A-Z]{n}`; any other sign as it
  is (`TG0000001234` → `TG\d{10}`, `SPXID00000000001A` → `SPXID\d{11}[A-Z]`, `260000ABCD1EFG` →
  `\d{6}[0-9A-Z]{8}`). The owner puts it right
  when it is wrong; the line under it says *Matches TG0000001234 on this label*, *Does not match …* or
  *Not a valid regex*. **Add** is off until the three are right; it writes the courier and a label profile named *Default*
  into `parser.toml` ([parser](../rules-file/parser.md)), then names the image with that profile. A refused name
  or form is said under the boxes and nothing is written. **Back** (and Esc) returns to the buttons.
- **Not a courier** answers for a buying channel's strip (`tokopedia | TikTok`, `TikTok Shop`, `Shopee`, …):
  the hash goes to `not_courier.logos` and the image is never asked about again.
- **I don't know** writes nothing and shows the next image: the problem stays, and **Ignore and continue**
  saves those orders with no courier. **Close** (and Esc) ends the fix; what was answered stays answered.
- An instant-service label's header images are never asked about: they are channel strips. A real courier
  logo on an instant label that names another courier gives the courier question
  ([D-APP-60](../decisions/app.md)). There is no question about a tag.
- **Try disabled profiles**, only while a label profile is off: see [below](#try-disabled-profiles). On New batch
  only; Check data's prompt has none.

## The read questions

The **Fix** of a problem about what the labels do not print ([D-APP-59](../decisions/app.md)) asks about
it one question at a time: each label page with no Order ID, each group of orders whose courier the clues
do not name, or each order with no tracking ID, the count saying which of how many (*2 of 5*). A question
whose answer a rule just saved has fixed too (another page the new form matches) is not asked. The label page
stands on the left, the answers on the right:

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  What is the Order ID of this page?                                                    │
│  ┌────────────┐   labels_1.pdf · page 3                                                │
│  │  (the      │   No Order ID was read on this page.                                   │
│  │   label    │   Order ID  [ZZ0000000803                      ]                       │
│  │   page)    │   For this batch only. To remember it for every batch, change Parse    │
│  │            │   rules.                                                               │
│  │            │   [Use] [Add pattern]                                                  │
│  │            │   Text before [Anywhere                     ]                          │
│  │            │               The text printed just before the ID. Leave it empty to   │
│  │            │               find the ID anywhere.                                    │
│  │            │   Form        [\d{18}                       ]                          │
│  │            │               Matches ZZ0000000803                                     │
│  │            │               Save writes it into Parse rules: Order ID.               │
│  │            │   [Save] [Back]                                                        │
│  └────────────┘   ─────────────────────────────────────────────────────────────────    │
│                   [Skip]                                                   [Close]     │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

- **The box** starts on the token of the page most like the ID, as **New courier** drafts it. **Use** gives
  the value typed to this batch only; it is kept with the batch, so **Read labels** reads it again, and a
  new batch or an amend asks again: the line under the box says so, and that Parse rules keep it for every
  batch ([D-UI-52](../decisions/ui-screens.md)), as **Add pattern** and **Change pattern** do. A value
  other than letters, digits and `-` is refused under the box (*An Order ID can only have letters, digits and
  -.*); while the box is empty **Use** is grey, *Type the Order ID first* or *Type the tracking ID first*.
- **Add pattern** (Order ID) opens a box for a regex that matches every Order ID of this style, drafted from the ID in
  the box (the page's token, or what the owner typed over it) and with the same *Matches …* line, for that ID,
  as the courier form, under a *Text before* box: the words printed just before the ID, empty (*Anywhere*)
  for an ID found anywhere on the label ([D-UI-53](../decisions/ui-screens.md)). **Save** adds the rule to
  `[[order_id]]` in `parser.toml` ([parser](../rules-file/parser.md)), so every such page finds its Order
  ID at the next **Read labels**: a rule with no Text before after the last such rule, one with it last; a
  rule the file already has (the same Text before and form) is not added twice. The line under the form
  says where: *Save writes it into Parse rules: Order ID.* With a Text before, **Save** first reads the page
  with the new rule; reading no Order ID there, it writes nothing and says which, in place of the
  *Matches* line, until either box is changed: *"No. Pesanan" is not printed on this label.* or *No ID that
  matches this pattern comes right after "No. Pesanan" on this label.* With the pattern's box empty **Save** is
  grey, *Type a pattern first*.
- **Change pattern** (tracking ID, of an order whose courier is known, or whose logo names one while the ID
  matches no form) opens that courier's form the same way, the draft of the ID in the box added after a `|` when the form does not match it, so its other
  IDs still do. It changes the first of that courier's profiles that is on, named under the box, on one
  line: *Save writes it into Parse rules: J&T Express · Default.*; a courier with no profile gets one, *Save
  writes it into Parse rules, in a new label profile: JNE · Default.* Its rule with the same Text before
  (letters only, any case)
  has its form changed; with none, the rule is added, with no Text before on top, else last. With a
  Text before, **Save** reads the order's label with it first, and refuses as **Add pattern** does. **New courier** (tracking ID, no courier) opens the courier form. **Back** and Esc return to
  the box.
- *Which courier delivers these 3 orders?* says what the clues say (*The logo says J&T Express, the tracking ID
  matches SiCepat.*; none, *Nothing on the label shows the courier.*; two logos naming two
  couriers, *The logos say Anteraja and IDX, …*, [D-UI-51](../decisions/ui-screens.md)) and has a button per courier, those a clue names in bold, and **New
  courier**, whose *Pattern* may stay empty when the page shows none: the courier then comes with no
  label profile. A courier picked is for these orders in this batch only, the same line under the buttons
  saying that Parse rules keep it.
- **Skip** shows the next question of the same problem, the last one ending the fix. **Close** (and Esc)
  ends it; what was answered stays answered. Nothing is passed over for good: an unanswered question stays
  a problem until **Ignore and continue**, which leaves the page out, or the order with no tracking ID or
  courier.
- **Try disabled profiles**, on the courier and tracking-ID questions while a label profile is off: see below. The
  Order ID question has none.

## Try disabled profiles

While a label profile is off, the logo prompt, the courier question and the tracking-ID question have
**Try disabled profiles** after their answers, on the courier question on a line of its own with **New courier**
([D-APP-65](../decisions/app.md)). It tries each profile that is off alone, as if it were on, on the label
of each order the question asks about that has no courier or no tracking ID (for the logo prompt, those
whose label carries the image); a profile matches an order when it names that order's courier as a profile
that is on would: logo and tracking ID agreeing, else its keywords. None matching says *No disabled profile
matches this label.* under the answers, which stay, and greys **Try disabled profiles** with that line on hover.
Those that match take the answers' place, the line about the buttons on top, a row each, set apart by a rule:

```
│  Use: for this batch only. Enable: for this batch and every later one.      │
│  SPX · Unsure matches these 2 orders.                                       │
│  [Use] [Enable] [Back]                                                      │
```

With several, **Back** stands under the last row.

- *matches this label.* for one order, with *It reads the tracking ID SPXID000000001.* when it reads one the
  order lacks; *matches 3 of 4 orders.* when it names only some.
- **Use** gives those orders the courier and the tracking IDs it reads, for this batch only, as a value
  typed is: kept with the batch, asked again by a new batch. On the logo prompt the image is passed over
  for this batch: the next batch asks about it again.
- **Enable** switches the profile on in `parser.toml`; the next **Read labels**, and every read after,
  names those labels.
- **Back** returns to the question's own answers, to type or pick by hand.

## The shop prompt

An order's account is its shop's ([accounts](../app/accounts.md#the-account-of-an-order)). The **Fix** of
*orders from a shop with no account* asks one question with a row for each shop name no account has, its
shop in a box and one list ([D-APP-37](../decisions/accounts.md)), the label page of a row at its left:

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│  Which account are these orders for?                                                 │
│  ┌────────────┐  The account of each shop will be remembered.                      │
│  │ the label  │                                                                      │
│  │ page of    │  ──────────────────────────────────────────────────────────────────  │
│  │ the row    │ ▌[Toko Gamma                 ]  12 orders  [New account          ▾]  │
│  │ marked     │ ▌                                          [Toko Gamma            ]  │
│  │            │  ──────────────────────────────────────────────────────────────────  │
│  │            │  [6280000000001              ]   1 order   [Choose an account    ▾]  │
│  │            │                                                     [Close] [Save]   │
│  └────────────┘                                                                      │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

- **The label page** at the left is the first page of a row's first order, so what to type is in sight: the
  first row's when the question opens, then the row last entered. With more than one row, that row is marked
  by the bar at its left. The title follows the count: *Which account is this order for?* for one order.
- **The list** of every row: the accounts, the new accounts other rows of the question name (*New: Toko
  Gamma*), and **New account**, which shows a box for the new account's name under the list.
- **A shop**: one row per distinct name read ([reading](../labels/reading.md#the-sender)), with its orders.
  Its box starts on the name read, or on the shop's phone where its labels print no name; a name read wrong is
  typed over as its labels print it, *Read as an Kilat* under the box while it differs. A phone is the shop
  only of labels that print no name ([reading](../labels/reading.md#the-sender)). **New account** starts
  on the shop in the box. **Save** writes every shop into `config.toml` with its account, so it is never asked
  again; a shop another copy of the app listed meanwhile keeps that account. A shop its labels do not print
  is refused above the buttons (*"Toko Tiada" is not printed on these labels. Type the sender as the label prints it.*)
  and nothing is written: it would find none of them.
- **Where a row starts**: with no account yet, a shop on **New account** with its name.
- **Save** is grey (*Fill in the shop and the account on each row first*) until every row has a shop and an account
  and every new account a name; a name refused ([accounts › Names](../app/accounts.md#names)) is said above the buttons (*Not saved: another account has the name "toko alfa".*). **Close** (and `Esc`) writes
  nothing: the problem stays, and **Ignore and continue** saves those orders under **No account**, their
  shop saved as read, asked about again at the next batch ([D-APP-58](../decisions/accounts.md)).
- A label with no sender is not asked about and its order is under **No account**.

## The pick

The **Fix** of *orders whose copies differ* lists each such order with its copies, as
[Repeated orders](duplicates.md#after-the-read) draws them: a radio per copy (its file, pages, courier and
tracking ID), *Leave out, save in a later batch*, and for an order a batch of this date saved, that batch's
label to keep. A pick is kept for this batch and waits for **Read labels**, as a fix does. **Close** (and
Esc) ends it. An order not picked keeps its first copy, or the label a batch of the date saved.
