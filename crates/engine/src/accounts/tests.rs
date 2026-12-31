use super::*;
use crate::label::find_sender;
use crate::text::{PageText, Run};

fn account(name: &str, shops: &[&str]) -> Account {
    Account {
        name: name.to_string(),
        shops: shops.iter().map(|shop| shop.to_string()).collect(),
    }
}

fn sender(line: &str) -> Sender {
    let page = PageText {
        text: line.to_string(),
        runs: vec![Run {
            x: 10.0,
            y: 300.0,
            right: 10.0 + 5.0 * line.chars().count() as f64,
            text: line.to_string(),
        }],
        ..PageText::default()
    };
    find_sender(&page).expect("a caption")
}

#[test]
fn an_account_name_follows_the_file_name_rule_and_is_unique() {
    let accounts = vec![account("Toko Alfa", &[])];
    let cases = [
        ("Toko Beta", None, Ok(())),
        ("Toko_2-B", None, Ok(())),
        ("", None, Err(NameError::NotAnAccountName)),
        (" Toko", None, Err(NameError::NotAnAccountName)),
        ("Toko & Co", None, Err(NameError::NotAnAccountName)),
        ("Toko  Dua", None, Err(NameError::NotAnAccountName)),
        ("TOKO ALFA", None, Err(NameError::AccountTaken)),
        ("TOKO ALFA", Some("Toko Alfa"), Ok(())),
        ("labels", None, Ok(())),
    ];
    for (name, renamed, want) in cases {
        let got = check_account_name(name, &accounts, renamed);
        assert_eq!(got, want, "{name:?}");
        if let Err(error) = got {
            assert!(!error.to_string().is_empty());
        }
    }
    assert!(check_account_name(&"x".repeat(40), &accounts, None).is_ok());
    assert_eq!(
        check_account_name(&"x".repeat(41), &accounts, None),
        Err(NameError::NotAnAccountName)
    );
}

#[test]
fn a_shop_belongs_to_one_account_only() {
    let accounts = vec![
        account("Toko Alfa", &["Toko Alfa"]),
        account("Toko Beta", &["Toko Beta"]),
    ];
    assert_eq!(check_shop_name("Toko Gamma & Co", &accounts), Ok(()));
    assert_eq!(
        check_shop_name("  ", &accounts),
        Err(NameError::NotAShopName)
    );
    assert_eq!(
        check_shop_name(&"x".repeat(81), &accounts),
        Err(NameError::NotAShopName)
    );
    let listed = check_shop_name("toko  BETA", &accounts).unwrap_err();
    assert_eq!(
        listed,
        NameError::ShopListed {
            account: "Toko Beta".into()
        }
    );
    assert!(listed.to_string().contains("Toko Beta"));
    assert!(same_shop("Tok o Alfa", "toko alfa"));
}

#[test]
fn the_longest_listed_shop_found_names_the_account() {
    let accounts = vec![
        account("Toko Alfa", &["Toko Alfa"]),
        account("Grosir", &["Toko Alfa Official", "Alfa"]),
        account("Toko Beta", &["Toko Beta"]),
    ];
    let cases = [
        (
            "Pengirim : Tok o Alfa Official 7",
            Some(("Grosir", "Toko Alfa Official")),
        ),
        (
            "Pengirim : Toko Alfa (+62)8****",
            Some(("Toko Alfa", "Toko Alfa")),
        ),
        ("Pengirim : TOKO BETA", Some(("Toko Beta", "Toko Beta"))),
        ("Pengirim : Toko Gamma", None),
    ];
    for (line, want) in cases {
        let got = account_of(&sender(line), &accounts);
        let want = want.map(|(account, shop)| OrderAccount {
            account: account.into(),
            shop: Some(shop.into()),
        });
        assert_eq!(got, want, "{line}");
    }
    let tie = vec![
        account("Pertama", &["Toko Alfa"]),
        account("Kedua", &["tokoalfa"]),
    ];
    assert_eq!(
        account_of(&sender("Pengirim : Toko Alfa"), &tie).map(|found| found.account),
        Some("Pertama".into()),
        "the same length: the one listed first"
    );
}

#[test]
fn a_shop_goes_to_a_listed_account_or_a_new_one() {
    let mut accounts = vec![account("Toko Alfa", &["Toko Alfa"])];
    let alfa = ShopAccount::Listed("Toko Alfa".into());
    add_shop(&mut accounts, " Toko Alfa Official ", &alfa).unwrap();
    add_shop(
        &mut accounts,
        "Toko Gamma",
        &ShopAccount::New("Toko Gamma".into()),
    )
    .unwrap();
    assert_eq!(
        accounts,
        [
            account("Toko Alfa", &["Toko Alfa", "Toko Alfa Official"]),
            account("Toko Gamma", &["Toko Gamma"]),
        ]
    );
    let before = accounts.clone();
    let refused = [
        (
            "toko gamma",
            alfa.clone(),
            NameError::ShopListed {
                account: "Toko Gamma".into(),
            },
        ),
        (
            "Toko Delta",
            ShopAccount::Listed("Toko Tiada".into()),
            NameError::NoAccount,
        ),
        (
            "Toko Delta",
            ShopAccount::New("toko alfa".into()),
            NameError::AccountTaken,
        ),
        (
            "Toko & Co",
            ShopAccount::New("Toko & Co".into()),
            NameError::NotAnAccountName,
        ),
    ];
    for (shop, to, error) in refused {
        assert_eq!(
            add_shop(&mut accounts, shop, &to),
            Err(error.clone()),
            "{shop}"
        );
        assert!(!error.to_string().is_empty());
    }
    assert_eq!(accounts, before, "nothing changes when a name is refused");
}

#[test]
fn one_save_makes_renames_deletes_and_gives_shops() {
    let before = [
        account("Toko Alfa", &["Alfa", "Beta"]),
        account("Toko Beta", &[]),
        account("Toko Gamma", &["Gamma"]),
        account("Toko Delta", &["Delta"]),
    ];
    let edit = |was: Option<&str>, name: &str, shops: &[&str]| AccountEdit {
        was: was.map(str::to_string),
        name: name.into(),
        shops: shops.iter().map(|shop| shop.to_string()).collect(),
    };
    let saved = |edits: &[AccountEdit]| edited_accounts(&before, edits, &["Toko Gamma".into()]);
    // Two names change places, a shop goes from one account to the other, a deleted one's is free.
    assert_eq!(
        saved(&[
            edit(Some("Toko Alfa"), "Toko Beta", &["Alfa"]),
            edit(Some("Toko Beta"), "Toko Alfa", &[" Beta "]),
            edit(None, "Toko Gamma", &["Gamma"]),
        ]),
        Ok(vec![
            account("Toko Beta", &["Alfa"]),
            account("Toko Alfa", &["Beta"]),
            account("Toko Delta", &["Delta"]),
            account("Toko Gamma", &["Gamma"]),
        ])
    );
    let listed = |account: &str| NameError::ShopListed {
        account: account.into(),
    };
    let new = |name: &str, shops: &[&str]| edit(None, name, shops);
    let refused = [
        (
            new("toko delta", &[]),
            "toko delta",
            NameError::AccountTaken,
        ),
        (new("No account", &[]), "No account", NameError::Reserved),
        (
            new("Toko & Co", &[]),
            "Toko & Co",
            NameError::NotAnAccountName,
        ),
        (new("New", &["del ta"]), "del ta", listed("Toko Delta")),
        (new("New", &["Two", "TWO"]), "TWO", listed("New")),
        (new("New", &[" "]), "", NameError::NotAShopName),
        (
            edit(Some("Toko Zeta"), "New", &[]),
            "Toko Zeta",
            NameError::NoAccount,
        ),
        (
            edit(Some("Toko Gamma"), "New", &[]),
            "Toko Gamma",
            NameError::NoAccount,
        ),
    ];
    for (edit, about, error) in refused {
        assert_eq!(saved(&[edit]), Err((about.to_string(), error)));
    }
}
