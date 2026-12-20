//! A shop the settings do not list: the answer written into the settings, and its refusals.

use std::fs;

use packing_engine::workflows::CONFIG_FILE;
use serde_json::{Value, json};

use super::{DAY, account, answer_shop, read, save, skipped, started};
use crate::settings;
use packing_engine::accounts::Account;

#[test]
fn a_shop_answer_is_written_into_the_settings_and_gives_the_orders_their_account() {
    let Some((program, state, _guard)) = started("app-shops") else {
        return skipped();
    };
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
        "shops": [{"name": "Toko Lain", "orders": 1, "files": [1]}],
    });
    assert_eq!(shown["shops"], prompt);
    assert_eq!(
        shown["shop_orders"][1],
        json!({"shop": "Toko Lain", "orders": 1}),
        "a shop not answered yet is named as read"
    );

    let answer = |account: Value| {
        let answer = json!({
            "shops": [{"read": "Toko Lain", "account": account}],
        });
        answer_shop(&state, &serde_json::from_value(answer).unwrap())
    };
    let to_contoh = json!({"listed": "Toko Contoh"});
    let refusals = [
        answer(json!({"new": "toko contoh"})),
        answer(json!({"new": "No Account"})),
        answer(json!({"listed": "Toko Tiada"})),
    ];
    let refusals: Vec<String> = refusals.into_iter().map(|r| r.err().unwrap()).collect();
    assert_eq!(
        refusals,
        [
            "Toko Lain: another account has that name.",
            "Toko Lain: another account has that name.",
            "Toko Lain: there is no account by that name.",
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

    listed(vec![contoh()]);
    read(&state);
    let shown = serde_json::to_value(answer(to_contoh).unwrap()).unwrap();
    assert_eq!(shown["shops"]["shops"], json!([]));
    let written = account("Toko Contoh", &["Toko Contoh", "Toko Lain"]);
    assert_eq!(settings::accounts(program.path()).unwrap(), [written]);
    let text = fs::read_to_string(program.path().join("data").join(CONFIG_FILE)).unwrap();
    assert!(text.contains("[[accounts]]"), "{text}");
    save(&state);
}

#[test]
fn a_shop_left_unanswered_saves_its_orders_with_the_name_read() {
    let Some((program, state, _guard)) = started("app-shops-skip") else {
        return skipped();
    };
    settings::change_accounts(program.path(), |now| {
        *now = vec![account("Toko Contoh", &["Toko Contoh"])];
        Ok(())
    })
    .unwrap();
    read(&state);
    save(&state);
    let orders = program.path().join("data").join(DAY).join("pages.csv");
    let text = fs::read_to_string(orders).unwrap();
    assert!(text.contains(",Toko Lain,"), "{text}");
    assert_eq!(
        settings::accounts(program.path()).unwrap(),
        [account("Toko Contoh", &["Toko Contoh"])],
        "nothing is written into the accounts"
    );
}
