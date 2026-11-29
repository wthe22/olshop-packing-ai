//! The fixture: the repeat fixture's first input, the date's three files as the store writes them
//! for one batch of it, and outputs made from it by `lopdf`. The input's pages 1, 2–3 and 6 are
//! orders 101 and 102 of Toko Alfa and 103 of Toko Beta, all in group Z; pages 4–5, order 102's
//! second copy, are left out.

use std::fs;
use std::path::{Path, PathBuf};

use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream, dictionary};
use packing_verify::Account;
use sha2::{Digest, Sha256};

pub const INPUT: &str = "labels-repeat-1.pdf";
pub const GROUP_FILE: &str = "1-Z Lainnya x3.pdf";
pub const SUMMARY_FILE: &str = "1 Summary.pdf";
pub const DATE: &str = "2026-10-08";

/// The kept copy of order 102's repeat, as `day.toml` writes it.
pub const KEPT: &str =
    "reason = \"repeat\"\n[label_batches.left_out.kept]\npdf = 1\npage_start = 2\n";

/// The accounts of `config.toml`: Toko Alfa and Toko Beta, each listing its own shop.
pub fn accounts() -> Vec<Account> {
    ["Toko Alfa", "Toko Beta"]
        .map(|name| Account {
            name: name.into(),
            shops: vec![name.into()],
        })
        .into()
}

pub fn testdata(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(name)
}

pub fn input_sha() -> String {
    format!("{:x}", Sha256::digest(fs::read(testdata(INPUT)).unwrap()))
}

pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("packing-verify-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(DATE)).unwrap();
        fs::create_dir_all(dir.join("partial")).unwrap();
        Folder(dir)
    }
    /// The date folder, which holds the inputs and the date's current files.
    pub fn date(&self) -> PathBuf {
        self.0.join(DATE)
    }
    pub fn partial(&self) -> PathBuf {
        self.0.join("partial")
    }
    /// The input stored in the date folder by its batch, number and short hash.
    pub fn store_input(&self) {
        let sha = input_sha();
        let name = format!("1 Input 01 {}.pdf", &sha[..12]);
        fs::copy(testdata(INPUT), self.date().join(name)).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A date's `day.toml`, `orders.csv` and `order-contents.toml`.
#[derive(Clone)]
pub struct Files {
    pub day: String,
    pub orders: String,
    pub contents: String,
}

impl Files {
    /// The three files of a date whose one live batch is `batch`; `reprints` is the TOML array.
    pub fn of(batch: u8, reprints: &str) -> Self {
        Files {
            day: day_toml(batch, reprints),
            orders: orders_csv(batch),
            contents: CONTENTS.to_string(),
        }
    }

    pub fn write(&self, dir: &Path) {
        fs::write(dir.join("day.toml"), &self.day).unwrap();
        fs::write(dir.join("orders.csv"), &self.orders).unwrap();
        fs::write(dir.join("order-contents.toml"), &self.contents).unwrap();
    }
}

fn day_toml(batch: u8, reprints: &str) -> String {
    let sha = input_sha();
    let zero = "0".repeat(64);
    let time = "2026-10-08T09:00:00+07:00";
    format!(
        r#"schema = "3.0"
date = "{DATE}"
orders_csv_sha256 = "{zero}"
order_contents_sha256 = "{zero}"
reprints = [{reprints}]

[input_pdfs.1]
filename = "{INPUT}"
size = 1000
hash_sha256 = "{sha}"
create_time = "{time}"
modify_time = "{time}"
order_count = 3
page_count = 6
couriers = ["jnt-express"]
warnings = []
errors = []

[label_sort_rules.1]
name = "default"
[[label_sort_rules.1.label_groups]]
code = "Z"
name = "Lainnya"

[[label_batches]]
id = {batch}
create_time = "{time}"
modify_time = "{time}"
input_pdfs = [1]
sort_rule_id = 1
earliest_ship_by_date = "{DATE}"
latest_ship_by_date = "{DATE}"
couriers = ["jnt-express"]
warnings = []
errors = []
order_count = 3
summary_pdf_path = "{SUMMARY_FILE}"
[[label_batches.result_groups]]
code = "Z"
output_path = "{GROUP_FILE}"
is_printed = false
[[label_batches.result_groups.order_contents]]
content_id = 1
order_count = 1
[[label_batches.picking_list]]
name = "Sepatu"
variant = ""
quantity = 3
[[label_batches.left_out]]
order_id = "580000000000000102"
pdf = 1
page_start = 4
page_end = 5
{KEPT}# sha256: {zero}
"#
    )
}

fn orders_csv(batch: u8) -> String {
    let mut text = "pdf_num,page_start,page_end,order_id,tracking_id,courier_code,shop,province,city,district,weight_grams,content_id,total_quantity,ship_by_date,batch_id,group_code,schema:3.0\n".to_string();
    let rows = [
        (1, 1, "101", "Toko Alfa", 1),
        (2, 3, "102", "Toko Alfa", 2),
        (6, 6, "103", "Toko Beta", 3),
    ];
    for (start, end, id, shop, content) in rows {
        text.push_str(&format!(
            "1,{start},{end},580000000000000{id},JY0000000{id},jnt-express,{shop},JAWA BARAT,KAB. CONTOH,\"CONTOH, \"\"TENGAH\"\"\",500,{content},1,{DATE},{batch},Z,\n"
        ));
    }
    text
}

const CONTENTS: &str = r#"schema = "1.1"
auto_increment = 4
[[order_content.1.items]]
name = "Sepatu"
variant = ""
quantity = 1
sku = "SKU-1"
[[order_content.2.items]]
name = "Sepatu"
variant = "Hitam"
quantity = 1
[[order_content.3.items]]
name = "Sepatu"
variant = "Putih"
quantity = 1
"#;

/// The input's pages in `order` (1-based), as a group PDF: the same page objects, another tree.
pub fn group_pdf(path: &Path, order: &[u32]) {
    let mut doc = Document::load(testdata(INPUT)).unwrap();
    let pages = doc.get_pages();
    let kids: Vec<Object> = order.iter().map(|n| Object::Reference(pages[n])).collect();
    let root = doc
        .catalog()
        .unwrap()
        .get(b"Pages")
        .unwrap()
        .as_reference()
        .unwrap();
    let tree = doc.get_object_mut(root).unwrap().as_dict_mut().unwrap();
    tree.set("Kids", kids);
    tree.set("Count", order.len() as i64);
    doc.compress();
    doc.save(path).unwrap();
}

/// `path` with its page `number` drawing a little more: a page of no input.
pub fn draw_on(path: &Path, number: u32) {
    let mut doc = Document::load(path).unwrap();
    let page = doc.get_pages()[&number];
    let content = doc.get_page_contents(page)[0];
    let stream = doc
        .get_object_mut(content)
        .unwrap()
        .as_stream_mut()
        .unwrap();
    let mut bytes = stream.decompressed_content().unwrap();
    bytes.extend_from_slice(
        b"
BT /F1 9 Tf 1 0 0 1 10 10 Tm (x) Tj ET",
    );
    stream.set_plain_content(bytes);
    doc.save(path).unwrap();
}

/// A one-page summary that prints `lines`.
pub fn summary_pdf(path: &Path, lines: &[String]) {
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding",
    });
    let mut operations = Vec::new();
    for (index, text) in lines.iter().enumerate() {
        operations.push(Operation::new("BT", vec![]));
        operations.push(Operation::new("Tf", vec!["F1".into(), 10.into()]));
        operations.push(Operation::new(
            "Td",
            vec![40.into(), (780 - 20 * index as i64).into()],
        ));
        operations.push(Operation::new(
            "Tj",
            vec![Object::string_literal(text.as_str())],
        ));
        operations.push(Operation::new("ET", vec![]));
    }
    let content = doc.add_object(Stream::new(
        dictionary! {},
        Content { operations }.encode().unwrap(),
    ));
    let page = doc.add_object(dictionary! {
        "Type" => "Page", "Parent" => pages_id, "Contents" => content,
        "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
    });
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1,
        }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    doc.save(path).unwrap();
}

pub fn right_summary() -> Vec<String> {
    vec![
        "3 orders - 3 units - 1 groups - printed 09:12".into(),
        "Toko Alfa 2 orders 2 units".into(),
        "Toko Beta 1 order 1 unit".into(),
        "6 pages read = 4 written + 2 left out (2 repeats, 0 saved earlier)".into(),
        "Z  Lainnya - 3 orders - 3 units".into(),
    ]
}

/// Whether any finding, error or warning, holds `text`.
pub fn has(findings: &packing_verify::Findings, text: &str) -> bool {
    findings
        .errors
        .iter()
        .chain(&findings.warnings)
        .any(|f| f.contains(text))
}
