//! `item_name_separators` of `config.toml` (rules-file/config.md, Item names): the default, an error
//! at its place, and Settings' text written with the rest of the file kept.

use packing_engine::accounts::Account;
use packing_engine::names::NameSeparators;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, SeparatorsError, load_workflows, separators_text,
    write_accounts, write_separators,
};

/// A config without the key, with a comment and a rule of the owner's.
const PLAIN: &str = "# Mine.\nschema = \"2.0\"\n\n# The daily rule.\n[[sort_rules]]\nname = \"harian\"\norder_by = []\n\n[[sort_rules.groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n";

fn separators(config: &str) -> NameSeparators {
    let rules = load_workflows(BUNDLED_PARSER, config).unwrap();
    rules.item_name_separators
}

#[test]
fn a_config_without_the_key_and_the_bundled_one_cut_at_a_pipe_with_its_spaces() {
    assert_eq!(separators(PLAIN), NameSeparators::default());
    assert_eq!(separators(BUNDLED_CONFIG), NameSeparators::default());
    assert_eq!(separators_text(&NameSeparators::default()), "\" | \"");
}

#[test]
fn a_blank_separator_is_an_error_at_its_place() {
    let text = "schema = \"2.0\"\nitem_name_separators = [\" | \", \" \"]\n";
    let error = load_workflows(BUNDLED_PARSER, text).unwrap_err();
    assert_eq!((error.line, error.col), (2, 32));
    assert!(error.message.contains("only spaces"), "{}", error.message);
}

#[test]
fn a_typed_text_is_written_under_the_schema_and_the_rest_of_the_file_stays() {
    let (written, rules) = write_separators(BUNDLED_PARSER, PLAIN, "\" | \",' / '").unwrap();
    let want = PLAIN.replace(
        "schema = \"2.0\"\n",
        "schema = \"2.0\"\nitem_name_separators = [\" | \", \" / \"]\n",
    );
    assert_eq!(written, want);
    assert_eq!(
        separators_text(&rules.item_name_separators),
        "\" | \", \" / \""
    );

    let (again, _) = write_separators(BUNDLED_PARSER, &written, "\" | \"").unwrap();
    assert_eq!(again, written.replace(", \" / \"]", "]"));
    let (none, rules) = write_separators(BUNDLED_PARSER, &written, "").unwrap();
    assert!(none.contains("item_name_separators = []\n"), "{none}");
    assert_eq!(rules.item_name_separators.texts(), [""; 0]);
}

#[test]
fn a_text_that_is_no_list_of_separators_is_refused() {
    let refused = |typed| write_separators(BUNDLED_PARSER, PLAIN, typed).unwrap_err();
    for typed in ["|", " | ", "\" | \" \" / \"", "1", "\"a\"]\nmore = [\"b\""] {
        assert_eq!(refused(typed), SeparatorsError::NotAList, "{typed}");
    }
    for typed in ["\"\"", "\" | \", \"  \""] {
        assert_eq!(refused(typed), SeparatorsError::Blank, "{typed}");
    }
}

#[test]
fn the_separators_stay_when_the_accounts_are_written() {
    let (text, _) = write_separators(BUNDLED_PARSER, BUNDLED_CONFIG, "\" / \"").unwrap();
    let account = Account {
        name: "Toko Alfa".into(),
        shops: vec!["Toko Alfa".into()],
    };
    let (written, rules) = write_accounts(BUNDLED_PARSER, &text, &[account]).unwrap();
    assert_eq!(separators_text(&rules.item_name_separators), "\" / \"");
    assert_eq!(rules.accounts.len(), 1, "{written}");
}
