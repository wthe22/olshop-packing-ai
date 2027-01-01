//! The made-up orders of the label fixtures. Every value is invented; none comes from `samples/`.

/// How a page's text is cut into text objects. The downloads hold one character per object; the
/// Shopee-style label's edge texts make its pages hold whole strings, which `packing-pdf` reads on
/// another path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Glyphs,
    Words,
}

/// The shop the fixtures' labels are sent by, and another account's shop.
pub const SHOP: &str = "Toko Contoh";
pub const OTHER_SHOP: &str = "Toko Lain";

/// The receivers' areas the labels print, made up; the last prints no district.
pub const AREAS: [&str; 3] = [
    "JAWA BARAT,KAB. CONTOH,CONTOH TENGAH",
    "DKI JAKARTA,KOTA CONTOH BARAT,KEBON CONTOH",
    "JAWA TIMUR,KOTA CONTOH,",
];

/// The weights the labels print, in grams.
pub const WEIGHTS: [u32; 3] = [490, 1000, 150];

/// Where a label prints its sender beside the `Pengirim` caption: three of the places the downloads
/// use, or no caption at all.
#[derive(Clone, Copy)]
pub enum Sender {
    Right(&'static str),
    /// In the caption's own text: `Pengirim : <name>`.
    Joined(&'static str),
    Under(&'static str),
    None,
}

impl Sender {
    pub fn name(self) -> Option<&'static str> {
        match self {
            Sender::Right(name) | Sender::Joined(name) | Sender::Under(name) => Some(name),
            Sender::None => None,
        }
    }
}

/// One row of a packing slip. A `*_lines` list fixes where the cell wraps; without one the cell
/// wraps on spaces at its column's width.
pub struct Row {
    pub name: &'static str,
    pub variation: &'static str,
    pub seller_sku: &'static str,
    pub quantity: u32,
    pub name_lines: Option<&'static [&'static str]>,
    pub variation_lines: Option<&'static [&'static str]>,
    pub seller_sku_lines: Option<&'static [&'static str]>,
    /// The end of the name's last line printed in bold right after the rest, as a label that
    /// switches font inside a word prints it.
    pub bold_tail: Option<&'static str>,
}

/// The packing slip printed under a label.
pub struct Slip {
    pub rows: Vec<Row>,
    /// The printed `Qty Total`, which need not be the rows' sum.
    pub qty_total: u32,
    /// Printed on a continuation page after the label page.
    pub message: Option<&'static str>,
}

/// One order's label as the fixture prints it, and what reading it must give.
pub struct Label {
    pub order_id: String,
    pub tracking_id: &'static str,
    /// The courier the reader names: from the tracking-ID form and, for J&T, the printed site.
    pub courier: &'static str,
    pub prints_jet_site: bool,
    /// `In transit by`, as printed: `dd/mm/yyyy HH:MM`.
    pub ship_by: Option<String>,
    /// Every character followed by a space, as some labels print their text.
    pub spaced: bool,
    pub sender: Sender,
    /// The line under the `Penerima :` caption, `province,city,district`; none: no caption.
    pub area: Option<&'static str>,
    /// The grams printed after the `Weight :` caption, in kilograms; none: no caption.
    pub weight_grams: Option<u32>,
    pub slip: Option<Slip>,
    pub style: Style,
}

impl Label {
    pub fn pages(&self) -> usize {
        match &self.slip {
            Some(Slip {
                message: Some(_), ..
            }) => 2,
            _ => 1,
        }
    }
}

struct Product {
    name: &'static str,
    seller_sku: &'static str,
}

const SEPATU: Product = Product {
    name: "Sepatu Standar Samping Motor | Pelindung Rantai",
    seller_sku: "SELL-SEP-01",
};
const SPION: Product = Product {
    name: "Spion Beat | Kaca Spion Motor Honda Beat",
    seller_sku: "SELL-SPI-01",
};
const KNALPOT: Product = Product {
    name: "Knalpot Racing Beat Full System",
    seller_sku: "",
};
const COVER: Product = Product {
    name: "Cover Body Mio | Plastik Body Motor",
    seller_sku: "",
};
const SPLIT: Product = Product {
    name: "Kaca Spion Motor Variasi",
    seller_sku: "",
};
const JOK: Product = Product {
    name: "Jok Kulit Vario | Custom",
    seller_sku: "SELL-JOK-01",
};
const FOOTSTEP: Product = Product {
    name: "Footstep Motor | Aluminium",
    seller_sku: "",
};

#[derive(Clone, Copy)]
enum Courier {
    Jnt,
    SiCepat,
    Idx,
}

/// (Order ID suffix, tracking ID, courier, lines as (product, quantity, variation)).
type Spec = (
    &'static str,
    &'static str,
    Courier,
    &'static [(&'static Product, u32, &'static str)],
);

const SLIP_ORDERS: [Spec; 21] = [
    (
        "001",
        "JY0000000101",
        Courier::Jnt,
        &[(&SEPATU, 1, "honda")],
    ),
    (
        "002",
        "000000000202",
        Courier::SiCepat,
        &[(&SEPATU, 1, "HONDA")],
    ),
    (
        "003",
        "JY0000000103",
        Courier::Jnt,
        &[(&SEPATU, 2, "honda")],
    ),
    (
        "004",
        "JY0000000104",
        Courier::Jnt,
        &[(&SPION, 1, "Standard")],
    ),
    (
        "005",
        "000000000205",
        Courier::SiCepat,
        &[(&SPION, 1, "Standard")],
    ),
    (
        "006",
        "TKP0000000106",
        Courier::Idx,
        &[(&SPION, 1, "Standard"), (&KNALPOT, 1, "Default")],
    ),
    // 006's lines in the other order: the same content.
    (
        "007",
        "JY0000000107",
        Courier::Jnt,
        &[(&KNALPOT, 1, "Default"), (&SPION, 1, "HONDA")],
    ),
    (
        "009",
        "000000000209",
        Courier::SiCepat,
        &[(&COVER, 3, "Default")],
    ),
    (
        "010",
        "000000000210",
        Courier::SiCepat,
        &[(&JOK, 3, "Default")],
    ),
    (
        "011",
        "000000000211",
        Courier::SiCepat,
        &[(&COVER, 3, "Default")],
    ),
    (
        "012",
        "JY0000000112",
        Courier::Jnt,
        &[(&COVER, 1, "Default")],
    ),
    ("013", "JY0000000113", Courier::Jnt, &[(&JOK, 1, "Default")]),
    (
        "014",
        "000000000214",
        Courier::SiCepat,
        &[(&FOOTSTEP, 1, "Default")],
    ),
    (
        "015",
        "JY0000000115",
        Courier::Jnt,
        &[(&SEPATU, 1, "honda")],
    ),
    (
        "016",
        "000000000216",
        Courier::SiCepat,
        &[(&SEPATU, 1, "honda")],
    ),
    (
        "017",
        "JY0000000117",
        Courier::Jnt,
        &[(&SEPATU, 2, "honda")],
    ),
    (
        "018",
        "JY0000000118",
        Courier::Jnt,
        &[(&SPION, 1, "Standard")],
    ),
    (
        "019",
        "000000000219",
        Courier::SiCepat,
        &[(&SPION, 1, "Standard")],
    ),
    (
        "020",
        "TKP0000000120",
        Courier::Idx,
        &[(&SPION, 1, "Standard"), (&KNALPOT, 1, "Default")],
    ),
    (
        "021",
        "000000000221",
        Courier::SiCepat,
        &[(&JOK, 3, "Default")],
    ),
    (
        "022",
        "000000000222",
        Courier::SiCepat,
        &[(&FOOTSTEP, 1, "Default")],
    ),
];

/// The orders of `labels-problems.pdf`, each with one thing the reader cannot do: a label read
/// whole, one with no Order ID, one with no tracking ID, one whose tracking ID fits no courier, one
/// whose J&T site and 12-digit SiCepat ID name two couriers, one with no packing slip, and one
/// whose slip is on the next page.
pub fn problem_labels() -> Vec<Label> {
    let label =
        |suffix: &str, tracking_id: &'static str, courier: &'static str, slip: bool| Label {
            order_id: if suffix.is_empty() {
                String::new()
            } else {
                order_id(suffix)
            },
            tracking_id,
            courier,
            prints_jet_site: courier == "J&T Express",
            ship_by: Some("09/10/2026 12:00".into()),
            spaced: false,
            sender: Sender::Right(SHOP),
            area: Some(AREAS[1]),
            weight_grams: Some(WEIGHTS[1]),
            slip: slip.then(|| Slip {
                rows: vec![row(&SPION, 1, "Kanan")],
                qty_total: 1,
                message: None,
            }),
            style: Style::Glyphs,
        };
    vec![
        label("801", "JY0000000801", "J&T Express", true),
        label("", "JY0000000802", "J&T Express", true),
        label("803", "", "", true),
        label("804", "ZZ0000000804", "", true),
        label("805", "000000000805", "J&T Express", true),
        label("806", "JY0000000806", "J&T Express", false),
        label("807", "JY0000000807", "J&T Express", false),
    ]
}

/// The label of `labels-two-orders.pdf`, with the items of both its orders, and its other Order ID.
pub fn two_orders() -> (Label, String) {
    let label = Label {
        order_id: order_id("601"),
        tracking_id: "JY0000000601",
        courier: "J&T Express",
        prints_jet_site: true,
        ship_by: Some("09/10/2026 12:00".into()),
        spaced: false,
        sender: Sender::Right(SHOP),
        area: Some(AREAS[0]),
        weight_grams: Some(WEIGHTS[0]),
        slip: Some(Slip {
            rows: vec![row(&SPION, 1, "Kanan"), row(&JOK, 2, "Default")],
            qty_total: 3,
            message: Some("Satu paket saja"),
        }),
        style: Style::Glyphs,
    };
    (label, order_id("602"))
}

/// The slip of the split label of `labels-problems.pdf`, printed on the page after it.
pub fn split_slip() -> Slip {
    Slip {
        rows: vec![row(&COVER, 2, "Hitam")],
        qty_total: 2,
        message: None,
    }
}

fn order_id(suffix: &str) -> String {
    format!("580000000000000{suffix}")
}

fn row(product: &Product, quantity: u32, variation: &'static str) -> Row {
    Row {
        name: product.name,
        variation,
        seller_sku: product.seller_sku,
        quantity,
        name_lines: None,
        variation_lines: None,
        seller_sku_lines: None,
        bold_tail: None,
    }
}

/// The orders of `labels-slip.pdf`, in page order.
pub fn slip_labels() -> Vec<Label> {
    let mut labels: Vec<Label> = SLIP_ORDERS
        .iter()
        .map(|&(suffix, tracking_id, courier, lines)| {
            let rows: Vec<Row> = lines
                .iter()
                .map(|&(product, quantity, variation)| row(product, quantity, variation))
                .collect();
            let qty_total = rows.iter().map(|row| row.quantity).sum();
            let number: u32 = suffix.parse().expect("numeric suffix");
            Label {
                order_id: order_id(suffix),
                tracking_id,
                courier: match courier {
                    Courier::Jnt => "J&T Express",
                    Courier::SiCepat => "",
                    Courier::Idx => "IDX",
                },
                prints_jet_site: matches!(courier, Courier::Jnt),
                ship_by: Some(format!("07/10/2026 {:02}:15", 10 + number % 6)),
                spaced: false,
                sender: match suffix {
                    "003" => Sender::Under(SHOP),
                    "022" => Sender::None,
                    _ if number % 5 == 1 => Sender::Joined(SHOP),
                    _ => Sender::Right(SHOP),
                },
                area: Some(AREAS[number as usize % AREAS.len()]),
                weight_grams: Some(WEIGHTS[number as usize % WEIGHTS.len()]),
                slip: Some(Slip {
                    rows,
                    qty_total,
                    message: (suffix == "004").then_some("Tolong bubble wrap, jangan dilipat"),
                }),
                style: Style::Glyphs,
            }
        })
        .collect();
    // Cells that wrap right after '-', and a printed total that is not the rows' sum.
    labels.push(Label {
        order_id: order_id("901"),
        tracking_id: "JY0000000901",
        courier: "J&T Express",
        prints_jet_site: true,
        ship_by: Some("07/10/2026 12:45".into()),
        spaced: false,
        sender: Sender::Right(SHOP),
        area: Some(AREAS[0]),
        weight_grams: Some(WEIGHTS[0]),
        slip: Some(Slip {
            rows: vec![
                Row {
                    name: "Cover Knalpot Beat FI 2012-2015 Full Set",
                    variation: "Yamaha-Mio",
                    seller_sku: "SPION-SCOL-DH-CY",
                    quantity: 1,
                    name_lines: Some(&["Cover Knalpot Beat", "FI 2012-", "2015 Full Set"]),
                    variation_lines: Some(&["Yamaha-", "Mio"]),
                    seller_sku_lines: Some(&["SPION-SCOL-DH-", "CY"]),
                    bold_tail: None,
                },
                row(
                    &Product {
                        name: "Spion Beat Samping",
                        seller_sku: "",
                    },
                    1,
                    "Default",
                ),
            ],
            qty_total: 3,
            message: None,
        }),
        style: Style::Glyphs,
    });
    // A 12-digit tracking ID and no courier text: the courier stays unknown.
    labels.push(Label {
        order_id: order_id("902"),
        tracking_id: "000000000902",
        courier: "",
        prints_jet_site: false,
        ship_by: None,
        spaced: false,
        sender: Sender::Joined(SHOP),
        area: None,
        weight_grams: None,
        slip: Some(Slip {
            rows: vec![row(
                &Product {
                    name: "Sepatu Standar",
                    seller_sku: "SELL-SEP-01",
                },
                2,
                "honda",
            )],
            qty_total: 2,
            message: None,
        }),
        style: Style::Glyphs,
    });
    labels
}

/// The orders of `labels-plain.pdf`: labels without a packing slip. The last page is drawn in
/// whole strings, so the reader's second path has a fixture too.
pub fn plain_labels() -> Vec<Label> {
    let plain = |suffix: &str, tracking_id, courier, ship_by: Option<&str>| Label {
        order_id: order_id(suffix),
        tracking_id,
        courier,
        prints_jet_site: courier == "J&T Express",
        ship_by: ship_by.map(str::to_string),
        spaced: false,
        sender: Sender::Right(SHOP),
        area: None,
        weight_grams: None,
        slip: None,
        style: Style::Glyphs,
    };
    vec![
        plain(
            "701",
            "JY0000000701",
            "J&T Express",
            Some("07/10/2026 09:00"),
        ),
        Label {
            spaced: true,
            ..plain("702", "TKP0000000702", "IDX", Some("07/10/2026 09:30"))
        },
        Label {
            style: Style::Words,
            ..plain("703", "000000000703", "", None)
        },
    ]
}

/// The two inputs of `labels-repeat-1.pdf` and `labels-repeat-2.pdf`: order 102 printed twice in a
/// row, each copy a label page and a continuation page; order 103 at the end of the first input
/// and again at the start of the second. Order 104 is drawn in whole strings, its product name
/// switching font inside a word, as the Shopee-style label prints it. The third input is order 103
/// printed again after its shipping changed: another courier and tracking ID.
pub fn repeat_inputs() -> [Vec<Label>; 3] {
    let label = |suffix: &str, tracking_id, courier, product: &Product, quantity, message| Label {
        order_id: order_id(suffix),
        tracking_id,
        courier,
        prints_jet_site: courier == "J&T Express",
        ship_by: Some("08/10/2026 23:59".into()),
        spaced: false,
        sender: Sender::Right(SHOP),
        area: Some(AREAS[1]),
        weight_grams: Some(WEIGHTS[1]),
        slip: Some(Slip {
            rows: vec![row(product, quantity, "Default")],
            qty_total: quantity,
            message,
        }),
        style: Style::Glyphs,
    };
    let second = || {
        label(
            "102",
            "JY0000000202",
            "J&T Express",
            &SPION,
            1,
            Some("Jangan dibanting"),
        )
    };
    let last = || label("103", "000000000203", "", &JOK, 1, None);
    let mut split = label("104", "TKP0000000204", "IDX", &SPLIT, 2, None);
    split.style = Style::Words;
    split.sender = Sender::Right(OTHER_SHOP);
    if let Some(slip) = split.slip.as_mut() {
        slip.rows[0].bold_tail = Some("ariasi");
    }
    [
        vec![
            label("101", "JY0000000201", "J&T Express", &SEPATU, 1, None),
            second(),
            second(),
            last(),
        ],
        vec![last(), split],
        vec![label("103", "TKP0000000303", "IDX", &JOK, 1, None)],
    ]
}
