//! The fixture: the repeat fixture's first input, the date's four files as the store writes them
//! for one batch of it, and outputs made from it by `lopdf`. The input's pages 1, 2–3 and 6 are
//! orders 101 and 102 of Toko Alfa and 103 of Toko Beta, all in group Z; pages 4–5, order 102's
//! second copy, are left out as a repeat.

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

/// `problems.toml` as the store writes it: order 102's second copy left out as a repeat.
pub const REPEAT: &str = "schema = \"1.0\"\n\n[[pages]]\npdf_id = 1\npage = 4\n\n[[pages.problems]]\ntype = \"repeat\"\n";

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
        fs::create_dir_all(dir.join("working")).unwrap();
        Folder(dir)
    }
    /// The date folder, which holds the inputs and the date's current files.
    pub fn date(&self) -> PathBuf {
        self.0.join(DATE)
    }
    pub fn work(&self) -> PathBuf {
        self.0.join("working")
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

/// A date's `day.toml`, `label-pages.csv`, `order-contents.csv` and `problems.toml`.
#[derive(Clone)]
pub struct Files {
    pub day: String,
    pub pages: String,
    pub contents: String,
    pub problems: String,
}

impl Files {
    /// The four files of a date whose one live batch is `batch`.
    pub fn of(batch: u8) -> Self {
        Files {
            day: day_toml(batch),
            pages: pages_csv(batch),
            contents: CONTENTS.to_string(),
            problems: REPEAT.to_string(),
        }
    }

    pub fn write(&self, dir: &Path) {
        fs::write(dir.join("day.toml"), &self.day).unwrap();
        let older = self.day.starts_with("schema = \"4.0\"");
        let pages = if older {
            "pages.csv"
        } else {
            "label-pages.csv"
        };
        fs::write(dir.join(pages), &self.pages).unwrap();
        fs::write(dir.join("order-contents.csv"), &self.contents).unwrap();
        fs::write(dir.join("problems.toml"), &self.problems).unwrap();
    }

    /// `label-pages.csv` with the row of `page` taken out.
    pub fn without_page(&mut self, page: u16) {
        let start = format!("1,{page},");
        let kept: Vec<&str> = (self.pages.lines())
            .filter(|line| !line.starts_with(&start))
            .collect();
        self.pages = format!("{}\n", kept.join("\n"));
    }
}

fn day_toml(batch: u8) -> String {
    let sha = input_sha();
    let zero = "0".repeat(64);
    let time = "2026-10-08T09:00:00+07:00";
    format!(
        r#"schema = "4.1"
sort_rule_syntax = 2
date = "{DATE}"

[input_pdfs.1]
file_name = "{INPUT}"
sha256 = "{sha}"
page_count = 6

[sort_rules.1]
name = "default"
order_by = ["content_orders desc", "order_content asc"]

[[sort_rules.1.groups]]
code = "Z"
name = "Lainnya"

[print_batches.{batch}]
create_time = "{time}"
modify_time = "{time}"
input_pdfs = [1]
sort_rule_id = 1

[[print_batches.{batch}.group_pdfs]]
code = "Z"
file_name = "{GROUP_FILE}"
is_printed = false
# sha256: {zero}
"#
    )
}

/// The pages of the input: orders 101, 102 (two pages) and 103 printed, order 102's second copy
/// not printed.
fn pages_csv(batch: u8) -> String {
    let mut text = "pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,tracking_id,content_id,total_quantity,ship_by_date,weight_grams,province,city,district,schema:1.0\n".to_string();
    let first = |page: u16, output: &str, id: &str, shop: &str, content: u16| {
        format!(
            "1,{page},{batch},{output},580000000000000{id},1,{shop},jnt-express,JY0000000{id},{content},1,{DATE},500,JAWA BARAT,KAB. CONTOH,\"CONTOH, \"\"TENGAH\"\"\",\n"
        )
    };
    text.push_str(&first(1, "Z,1", "101", "Toko Alfa", 1));
    text.push_str(&first(2, "Z,2", "102", "Toko Alfa", 2));
    text.push_str(&format!(
        "1,3,{batch},Z,3,580000000000000102,2,,,,,,,,,,,\n"
    ));
    text.push_str(&first(4, ",", "102", "Toko Alfa", 2));
    text.push_str(&format!("1,5,{batch},,,580000000000000102,2,,,,,,,,,,,\n"));
    text.push_str(&first(6, "Z,4", "103", "Toko Beta", 3));
    text
}

const CONTENTS: &str = "content_id,name,variant,quantity,sku,schema:1.0
1,Sepatu,,1,SKU-1,
2,Sepatu,Hitam,1,,
3,Sepatu,Putih,1,,
";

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
        "Z  Lainnya - 3 labels - 3 units".into(),
    ]
}

/// Whether any finding, error or warning, holds `text`.
pub fn has(findings: &packing_verify::Findings, text: &str) -> bool {
    findings
        .errors
        .iter()
        .chain(&findings.warnings)
        .any(|f| f.text.contains(text))
}
