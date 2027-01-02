//! A shop the settings do not list: the answer written into the settings, and its refusals.

use std::fs;

use packing_engine::workflows::CONFIG_FILE;
use serde_json::{Value, json};

use super::{DAY, account, answer_shop, read, save, started};
use crate::settings;
use packing_engine::accounts::Account;

#[test]
fn a_shop_answer_is_written_into_the_settings_and_gives_the_orders_their_account() {
    let (program, state, _guard) = started("app-shops");
    let listed = |accounts: Vec<Account>| {
        settings::change_accounts(program.path(), |now| {
            *now = accounts;
            Ok(())
        })
        .unwrap();
    };
    let contoh = || account("Toko Contoh", &["Toko Contoh"]);
    listed(vec![contoh()]);
    let shown = serde_json::to_value(read(&state)).unwrap();
    let prompt = json!({
        "accounts": ["Toko Contoh"],
        "shops": [{
            "name": "Toko Lain",
            "orders": 1,
            "files": [1],
            "at": {"input": 1, "page": 2},
        }],
    });
    assert_eq!(shown["shops"], prompt);
    assert_eq!(
        shown["batch_shops"][1],
        json!("Toko Lain"),
        "a shop not answered yet is named as read"
    );

    let answer_as = |shop: &str, account: Value| {
        let answer = json!({
            "shops": [{"read": "Toko Lain", "shop": shop, "account": account}],
        });
        answer_shop(&state, &serde_json::from_value(answer).unwrap())
    };
    let answer = |account: Value| answer_as("Toko Lain", account);
    let to_contoh = json!({"listed": "Toko Contoh"});
    let refusals = [
        answer(json!({"new": "toko contoh"})),
        answer(json!({"new": "No Account"})),
        answer(json!({"listed": "Toko Tiada"})),
        answer_as(" Toko Tiada ", to_contoh.clone()),
        answer_as("", to_contoh.clone()),
    ];
    let refusals: Vec<String> = refusals.into_iter().map(|r| r.err().unwrap()).collect();
    assert_eq!(
        refusals,
        [
            r#"Not saved: another account has the name "toko contoh"."#,
            r#"Not saved: "No account" is used for shops without an account. Use another name."#,
            "Not saved: Toko Tiada was renamed or deleted after the labels were read. Read the labels \
             again.",
            r#""Toko Tiada" is not printed on these labels. Type the sender as the label prints it."#,
            r#""" is not printed on these labels. Type the sender as the label prints it."#,
        ]
    );
    assert_eq!(settings::accounts(program.path()).unwrap(), [contoh()]);

    // Another copy of the app lists the shop meanwhile: its account stands.
    let lain = account("Toko Lain", &["Toko Lain"]);
    listed(vec![contoh(), lain.clone()]);
    let shown = serde_json::to_value(answer(to_contoh.clone()).unwrap()).unwrap();
    assert_eq!(shown["shops"]["shops"], json!([]));
    assert_eq!(
        settings::accounts(program.path()).unwrap(),
        [contoh(), lain]
    );

    // A part of the name its labels print, typed in place of the name read.
    listed(vec![contoh()]);
    read(&state);
    let shown = serde_json::to_value(answer_as(" Lain ", to_contoh).unwrap()).unwrap();
    assert_eq!(shown["shops"]["shops"], json!([]));
    let written = account("Toko Contoh", &["Toko Contoh", "Lain"]);
    assert_eq!(settings::accounts(program.path()).unwrap(), [written]);
    let text = fs::read_to_string(program.path().join("data").join(CONFIG_FILE)).unwrap();
    assert!(text.contains("[[accounts]]"), "{text}");
    save(&state);
}

#[test]
fn a_shop_left_unanswered_saves_its_orders_with_the_name_read() {
    let (program, state, _guard) = started("app-shops-skip");
    settings::change_accounts(program.path(), |now| {
        *now = vec![account("Toko Contoh", &["Toko Contoh"])];
        Ok(())
    })
    .unwrap();
    read(&state);
    save(&state);
    let orders = program
        .path()
        .join("data")
        .join(DAY)
        .join("label-pages.csv");
    let text = fs::read_to_string(orders).unwrap();
    assert!(text.contains(",Toko Lain,"), "{text}");
    assert_eq!(
        settings::accounts(program.path()).unwrap(),
        [account("Toko Contoh", &["Toko Contoh"])],
        "nothing is written into the accounts"
    );
}
