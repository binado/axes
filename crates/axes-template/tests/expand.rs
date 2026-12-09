#![allow(missing_docs)]

use axes_template::error::{ExpandError, Found, LookupError, LookupErrorKind};
use axes_template::{Error, Expander, Index, Order, Template};
use serde_json::json;

fn argv(
    value: serde_json::Value,
    words: &[&str],
    order: Option<&Order>,
) -> Result<Vec<Vec<String>>, Error> {
    let template = Template::parse(words).unwrap();
    Expander::new(&template)
        .source(&value)
        .order(order)
        .expand()
        .map(|commands| {
            commands
                .into_iter()
                .map(|command| command.words().to_vec())
                .collect()
        })
}

fn commands(value: serde_json::Value, words: &[&str]) -> Vec<Vec<String>> {
    argv(value, words, None).unwrap()
}

fn index(letter: char) -> Index {
    Index::try_from(letter).unwrap()
}

fn lines(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(|word| (*word).to_owned()).collect())
        .collect()
}

fn expand_error(value: serde_json::Value, words: &[&str], order: Option<&Order>) -> ExpandError {
    match argv(value, words, order) {
        Err(Error::Expand(error)) => error,
        Err(error) => panic!("expected an expand error, got {error}"),
        Ok(commands) => panic!("expected an expand error, got {commands:?}"),
    }
}

fn lookup_error(value: serde_json::Value, words: &[&str]) -> LookupError {
    match argv(value, words, None) {
        Err(Error::Lookup(error)) => error,
        Err(error) => panic!("expected a lookup error, got {error}"),
        Ok(commands) => panic!("expected a lookup error, got {commands:?}"),
    }
}

#[test]
fn literals_and_bare_braces_stay_one_command() {
    assert_eq!(
        commands(json!({}), &["echo", "say {hi}", "a}b", "{name}", "%%{x}"]),
        lines(&[&["echo", "say {hi}", "a}b", "{name}", "%{x}"]])
    );
}

#[test]
fn scalars_are_repeated_and_rendered_as_text() {
    assert_eq!(
        commands(
            json!({"version": 1.10, "count": 2, "flag": true, "name": "a b"}),
            &[
                "%{file:name}",
                "%{file:version}",
                "%{file:count}",
                "%{file:flag}"
            ]
        ),
        lines(&[&["a b", "1.1", "2", "true"]])
    );
}

#[test]
fn a_single_match_is_repeated_across_the_varying_axis() {
    let value = json!({
        "target": {"zz": "wasm", "aa": "gnu"},
        "profile": {"only": "dev"}
    });

    let expected = lines(&[&["wasm", "dev"], &["gnu", "dev"]]);
    assert_eq!(
        commands(value.clone(), &["%{file:target/*}", "%{file:profile/*}"]),
        expected
    );
    assert_eq!(
        argv(
            value.clone(),
            &["%i{file:target/*}", "%i{file:profile/*}"],
            None
        )
        .unwrap(),
        expected
    );
    assert_eq!(
        argv(value, &["%i{file:target/*}", "%j{file:profile/*}"], None).unwrap(),
        expected
    );
}

#[test]
fn two_single_matches_are_constants() {
    assert_eq!(
        commands(
            json!({"target": {"only": "wasm"}, "profile": {"only": "dev"}}),
            &["%{file:target/*}", "%{file:profile/*}"]
        ),
        lines(&[&["wasm", "dev"]])
    );
}

#[test]
fn one_axis_follows_file_order_with_or_without_an_index() {
    let value = json!({"target": {"zz": "wasm", "aa": "gnu"}});
    let words = &["cargo", "build", "--target", "%{file:target/*}"];
    let expected = lines(&[
        &["cargo", "build", "--target", "wasm"],
        &["cargo", "build", "--target", "gnu"],
    ]);

    assert_eq!(commands(value.clone(), words), expected);
    assert_eq!(
        commands(value, &["cargo", "build", "--target", "%i{file:target/*}"]),
        expected
    );
}

#[test]
fn the_same_path_twice_is_one_axis() {
    let value = json!({"target": {"zz": "wasm", "aa": "gnu"}});
    let expected = lines(&[&["wasm", "wasm"], &["gnu", "gnu"]]);

    assert_eq!(
        commands(value.clone(), &["%{file:target/*}", "%{file:target/*}"]),
        expected
    );
    assert_eq!(
        argv(value, &["%i{file:target/*}", "%i{file:target/*}"], None).unwrap(),
        expected
    );
}

#[test]
fn a_prefixed_placeholder_stays_one_argument() {
    assert_eq!(
        commands(
            json!({"target": {"zz": "wasm", "aa": "gnu"}}),
            &["echo", "--target=%{file:target/*}"]
        ),
        lines(&[&["echo", "--target=wasm"], &["echo", "--target=gnu"]])
    );
}

#[test]
fn a_star_can_change_the_program() {
    let commands = Expander::new(&Template::parse(["%{file:cmd/*}", "run"]).unwrap())
        .source(&json!({"cmd": {"zz": "echo", "aa": "printf"}}))
        .expand()
        .unwrap();

    assert_eq!(commands[0].words(), ["echo", "run"]);
    assert_eq!(commands[1].words(), ["printf", "run"]);
}

#[test]
fn an_empty_template_has_no_words() {
    let command = Expander::new(&Template::parse(Vec::<&str>::new()).unwrap())
        .expand()
        .unwrap()
        .pop()
        .unwrap();

    assert!(command.words().is_empty());
}

#[test]
fn nested_stars_read_the_terminal_scalar_and_ignore_unused_keys() {
    assert_eq!(
        commands(
            json!({
                "builds": {
                    "zz": {"target": "wasm", "extra": 1},
                    "aa": {"target": "gnu"}
                }
            }),
            &["%{file:builds/*/target}"]
        ),
        lines(&[&["wasm"], &["gnu"]])
    );
}

#[test]
fn arrays_expand_by_index() {
    assert_eq!(
        commands(json!({"flags": [true, false]}), &["%{file:flags/*}"]),
        lines(&[&["true"], &["false"]])
    );
}

#[test]
fn a_shared_index_pairs_objects_by_key_in_first_axis_order() {
    let value = json!({
        "target": {"zz": "wasm", "aa": "gnu"},
        "profile": {"aa": "release", "zz": "dev"}
    });

    assert_eq!(
        argv(value, &["%i{file:target/*}", "%i{file:profile/*}"], None).unwrap(),
        lines(&[&["wasm", "dev"], &["gnu", "release"]])
    );
}

#[test]
fn a_shared_index_pairs_nested_fields_of_one_object_by_key() {
    let value = json!({
        "builds": {
            "zz": {"target": "wasm", "profile": "dev"},
            "aa": {"target": "gnu", "profile": "release"}
        }
    });

    assert_eq!(
        argv(
            value,
            &["%i{file:builds/*/target}", "%i{file:builds/*/profile}"],
            None
        )
        .unwrap(),
        lines(&[&["wasm", "dev"], &["gnu", "release"]])
    );
}

#[test]
fn a_shared_index_pairs_arrays_by_index() {
    assert_eq!(
        argv(
            json!({"target": ["a", "b"], "profile": ["b", "a"]}),
            &["%i{file:target/*}", "%i{file:profile/*}"],
            None
        )
        .unwrap(),
        lines(&[&["a", "b"], &["b", "a"]])
    );
}

#[test]
fn different_indices_cross_in_template_order_with_the_last_fastest() {
    assert_eq!(
        argv(
            json!({
                "a": ["a1", "a2"],
                "b": ["b1", "b2"],
                "c": ["c1", "c2"]
            }),
            &["%i{file:a/*}", "%j{file:b/*}", "%k{file:c/*}"],
            None
        )
        .unwrap(),
        lines(&[
            &["a1", "b1", "c1"],
            &["a1", "b1", "c2"],
            &["a1", "b2", "c1"],
            &["a1", "b2", "c2"],
            &["a2", "b1", "c1"],
            &["a2", "b1", "c2"],
            &["a2", "b2", "c1"],
            &["a2", "b2", "c2"],
        ])
    );
}

#[test]
fn different_indices_ignore_keys_and_can_mix_objects_with_arrays() {
    assert_eq!(
        argv(
            json!({
                "target": {"zz": "wasm", "aa": "gnu"},
                "profile": ["dev", "release"]
            }),
            &["%i{file:target/*}-%j{file:profile/*}"],
            None
        )
        .unwrap(),
        lines(&[
            &["wasm-dev"],
            &["wasm-release"],
            &["gnu-dev"],
            &["gnu-release"],
        ])
    );
}

fn loc(error: &LookupError) -> String {
    error.location.to_string()
}

fn many(count: usize) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    for index in 0..count {
        object.insert(format!("k{index}"), json!("x"));
    }
    serde_json::Value::Object(object)
}

#[test]
fn two_varying_axes_require_an_index() {
    let value = json!({
        "target": {"zz": "wasm", "aa": "gnu"},
        "profile": {"zz": "dev", "aa": "release"}
    });

    assert_eq!(
        expand_error(value, &["%{file:target/*}", "%{file:profile/*}"], None),
        ExpandError::IndexRequired {
            placeholders: vec![
                "%{file:target/*}".to_owned(),
                "%{file:profile/*}".to_owned()
            ],
        }
    );
}

#[test]
fn every_varying_axis_needs_an_index_once_two_vary() {
    let value = json!({
        "target": {"zz": "wasm", "aa": "gnu"},
        "profile": {"zz": "dev", "aa": "release"},
        "only": {"x": "constant"}
    });
    let error = expand_error(
        value,
        &["%i{file:target/*}", "%{file:profile/*}", "%{file:only/*}"],
        None,
    );
    assert_eq!(
        error,
        ExpandError::IndexRequired {
            placeholders: vec!["%{file:profile/*}".to_owned()],
        }
    );
    assert_eq!(
        error.to_string(),
        "two or more varying placeholders need an index, as in `%i{...}` and `%j{...}`: `%{file:profile/*}`"
    );
}

#[test]
fn an_unlabelled_list_beside_the_same_list_with_an_index_is_two_axes() {
    assert_eq!(
        without_file(&["%{a,b}", "%i{a,b}"], None)
            .unwrap_err()
            .to_string(),
        "two or more varying placeholders need an index, as in `%i{...}` and `%j{...}`: `%{a,b}`"
    );
}

#[test]
fn a_shared_index_rejects_axes_that_capture_different_keys() {
    let mismatched = json!({
        "target": {"zz": "wasm", "aa": "gnu"},
        "profile": {"zz": "dev", "bb": "release"}
    });
    let expected = ExpandError::IndexMismatch {
        index: index('i'),
        first: "%i{file:target/*}".to_owned(),
        other: "%i{file:profile/*}".to_owned(),
    };
    assert_eq!(
        expand_error(
            mismatched,
            &["%i{file:target/*}", "%i{file:profile/*}"],
            None
        ),
        expected
    );

    let longer = json!({
        "target": {"zz": "wasm", "aa": "gnu"},
        "profile": {"zz": "dev", "aa": "release", "mm": "extra"}
    });
    assert_eq!(
        expand_error(longer, &["%i{file:target/*}", "%i{file:profile/*}"], None),
        expected
    );

    let arrays = json!({"target": ["wasm", "gnu"], "profile": ["dev", "release", "extra"]});
    assert_eq!(
        expand_error(arrays, &["%i{file:target/*}", "%i{file:profile/*}"], None),
        expected
    );
}

#[test]
fn a_shared_index_rejects_an_object_with_an_array_in_either_order() {
    let value = json!({
        "target": {"zz": "wasm", "aa": "gnu"},
        "profile": ["dev", "release"]
    });

    assert_eq!(
        expand_error(
            value.clone(),
            &["%i{file:target/*}", "%i{file:profile/*}"],
            None
        ),
        ExpandError::IndexMismatch {
            index: index('i'),
            first: "%i{file:target/*}".to_owned(),
            other: "%i{file:profile/*}".to_owned(),
        }
    );
    assert_eq!(
        expand_error(value, &["%i{file:profile/*}", "%i{file:target/*}"], None),
        ExpandError::IndexMismatch {
            index: index('i'),
            first: "%i{file:profile/*}".to_owned(),
            other: "%i{file:target/*}".to_owned(),
        }
    );
}

#[test]
fn a_shared_index_pairs_segment_granular_captures() {
    let value =
        json!({"out": {"lib-a": "liba", "bin-a": "bina", "lib-b": "libb", "bin-b": "binb"}});

    assert_eq!(
        expand_error(
            value.clone(),
            &["%i{file:out/lib-*}", "%i{file:out/bin-*}"],
            None
        ),
        ExpandError::IndexMismatch {
            index: index('i'),
            first: "%i{file:out/lib-*}".to_owned(),
            other: "%i{file:out/bin-*}".to_owned(),
        }
    );
    assert_eq!(
        argv(value, &["%i{file:out/lib-*}", "%j{file:out/bin-*}"], None).unwrap(),
        lines(&[
            &["liba", "bina"],
            &["liba", "binb"],
            &["libb", "bina"],
            &["libb", "binb"],
        ])
    );
}

#[test]
fn three_axes_with_one_index_pair_by_key() {
    let value = json!({
        "a": {"x": "a1", "y": "a2"},
        "b": {"y": "b2", "x": "b1"},
        "c": {"x": "c1", "y": "c2"}
    });
    assert_eq!(
        argv(
            value,
            &["%i{file:a/*}", "%i{file:b/*}", "%i{file:c/*}"],
            None
        )
        .unwrap(),
        lines(&[&["a1", "b1", "c1"], &["a2", "b2", "c2"]])
    );
}

#[test]
fn crossing_rejects_a_product_that_does_not_fit() {
    // 17 indices of 16 values: 2^68 commands.
    let letters: Vec<char> = ('a'..='q').collect();
    let mut object = serde_json::Map::new();
    let mut words = Vec::with_capacity(letters.len());
    for letter in &letters {
        words.push(format!("%{letter}{{file:{letter}/*}}"));
        object.insert(letter.to_string(), many(16));
    }
    let word_refs: Vec<&str> = words.iter().map(String::as_str).collect();

    let error = expand_error(serde_json::Value::Object(object), &word_refs, None);
    let ExpandError::TooLarge { indices } = &error else {
        panic!("expected TooLarge, got {error:?}");
    };
    let named: Vec<char> = indices.iter().map(|index| index.as_char()).collect();
    assert_eq!(named, letters);
    assert!(
        error
            .to_string()
            .starts_with("the product of indices `a`, `b`, `c`")
    );
}

#[test]
fn crossing_rejects_a_product_that_fits_usize_but_not_memory() {
    let mut value = serde_json::Map::new();
    let mut words = Vec::new();
    for letter in 'a'..='i' {
        value.insert(format!("a{letter}"), many(100));
        words.push(format!("%{letter}{{file:a{letter}/*}}"));
    }
    let word_refs: Vec<&str> = words.iter().map(String::as_str).collect();

    assert!(matches!(
        expand_error(serde_json::Value::Object(value), &word_refs, None),
        ExpandError::TooLarge { .. }
    ));
}

#[test]
fn alternation_selects_named_keys_in_file_order() {
    let value = json!({"builds": {
        "musl": {"target": "m"}, "msvc": {"target": "v"}, "gnu": {"target": "g"}
    }});
    assert_eq!(
        commands(value, &["%{file:builds/{gnu,musl}/target}"]),
        lines(&[&["m"], &["g"]])
    );
}

#[test]
fn wildcards_match_within_one_key() {
    let value = json!({"k": {"a1": "1", "a2": "2", "b1": "3", "ab": "4"}});
    assert_eq!(
        commands(value.clone(), &["%{file:k/a?}"]),
        lines(&[&["1"], &["2"], &["4"]])
    );
    assert_eq!(
        commands(value.clone(), &["%{file:k/[ab]1}"]),
        lines(&[&["1"], &["3"]])
    );
    assert_eq!(
        commands(value.clone(), &["%{file:k/[!a]*}"]),
        lines(&[&["3"]])
    );
    assert_eq!(commands(value, &["%{file:k/[a-b]2}"]), lines(&[&["2"]]));
}

#[test]
fn several_stars_in_one_placeholder_walk_every_level() {
    let value = json!({"a": {"x": {"p": "1", "q": "2"}, "y": {"p": "3"}}});
    assert_eq!(
        commands(value, &["%{file:a/*/*}"]),
        lines(&[&["1"], &["2"], &["3"]])
    );
}

#[test]
fn a_globstar_spans_levels_and_each_value_appears_once() {
    let value = json!({
        "name": "root",
        "a": {"name": "a", "b": {"name": "ab"}},
        "c": [{"name": "c0"}]
    });
    assert_eq!(
        commands(value.clone(), &["%{file:**/name}"]),
        lines(&[&["root"], &["a"], &["ab"], &["c0"]])
    );

    let value = json!({"a": {"x": {"x": {"y": "once"}}}});
    assert_eq!(commands(value, &["%{file:**/x/y}"]), lines(&[&["once"]]));
}

#[test]
fn a_globstar_pairs_by_spanned_segments() {
    let value = json!({
        "a": {"t": "ta", "p": "pa"},
        "b": {"n": {"t": "tb", "p": "pb"}}
    });
    assert_eq!(
        argv(value, &["%i{file:**/t}", "%i{file:**/p}"], None).unwrap(),
        lines(&[&["ta", "pa"], &["tb", "pb"]])
    );
}

#[test]
fn a_single_object_or_array_match_is_a_constant() {
    let value = json!({"one": {"only": "x"}, "arr": ["y"], "many": ["1", "2"]});
    assert_eq!(
        commands(value, &["%{file:one/*}", "%{file:arr/*}", "%{file:many/*}"]),
        lines(&[&["x", "y", "1"], &["x", "y", "2"]])
    );
}

#[test]
fn array_elements_are_segments_named_by_their_index() {
    let value = json!({"items": ["zero", "one", "two"]});
    assert_eq!(
        commands(value.clone(), &["%{file:items/1}"]),
        lines(&[&["one"]])
    );
    assert_eq!(
        commands(value, &["%{file:items/[02]}"]),
        lines(&[&["zero"], &["two"]])
    );
}

#[test]
fn keys_are_not_trimmed_and_dots_are_ordinary_characters() {
    let error = lookup_error(json!({"target": {"a": "1"}}), &["%{file: target/*}"]);
    assert_eq!(error.kind, LookupErrorKind::NoMatch);

    assert_eq!(
        commands(
            json!({"a.b": {"c": "ok"}, "a": {"b": {"c": "no"}}}),
            &["%{file:a.b/c}"]
        ),
        lines(&[&["ok"]])
    );
    assert_eq!(
        commands(json!({"python3.11": {"x": "1"}}), &["%{file:python3.*/x}"]),
        lines(&[&["1"]])
    );
    assert_eq!(
        commands(json!({"a b": 1}), &["%{file:a b}"]),
        lines(&[&["1"]])
    );
}

#[test]
fn paths_that_do_not_match_are_skipped() {
    let value = json!({"items": [{"name": "ok"}, {"other": 1}, "text", []]});
    assert_eq!(
        commands(value, &["%{file:items/*/name}"]),
        lines(&[&["ok"]])
    );
}

#[test]
fn a_pattern_that_matches_nothing_is_an_error_at_the_root() {
    for (value, word) in [
        (json!({}), "%{file:name}"),
        (json!({"t": {}}), "%{file:t/*}"),
        (json!({"t": []}), "%{file:t/*}"),
        (json!({"t": "w"}), "%{file:t/*}"),
        (json!("w"), "%{file:*}"),
        (json!({"a": {"b": {"c": 1}}}), "%{file:**/zzz}"),
    ] {
        let error = lookup_error(value, &[word]);
        assert_eq!(
            (error.kind.clone(), loc(&error)),
            (LookupErrorKind::NoMatch, String::new()),
            "{word}"
        );
    }
    assert_eq!(
        lookup_error(json!({}), &["%{file:name}"]).to_string(),
        "invalid value for `%{file:name}`: no match"
    );
}

#[test]
fn the_first_pattern_without_matches_is_reported() {
    let error = lookup_error(json!({"a": "1"}), &["%{file:a}", "%{file:b}", "%{file:c}"]);
    assert_eq!(error.pattern, "file:b");
}

#[test]
fn a_match_on_null_or_a_container_is_an_error_at_its_location() {
    for (value, word, at) in [
        (json!({"name": null}), "%{file:name}", "name"),
        (json!({"name": {"a": 1}}), "%{file:name}", "name"),
        (
            json!({"items": [{"name": "ok"}, {"name": null}]}),
            "%{file:items/*/name}",
            "items/1/name",
        ),
        (
            json!({"a": {"name": {"x": 1}}}),
            "%{file:**/name}",
            "a/name",
        ),
        (json!({"a": {"b.c": {"x": 1}}}), "%{file:a/*}", "a/b.c"),
        (json!({"a": {"b c": {"x": 1}}}), "%{file:a/*}", "a/\"b c\""),
    ] {
        let error = lookup_error(value, &[word]);
        assert_eq!(
            (
                matches!(error.kind, LookupErrorKind::NotScalar(_)),
                loc(&error)
            ),
            (true, at.to_owned()),
            "{word}"
        );
    }
    assert_eq!(
        lookup_error(json!({"a": [null]}), &["%{file:a/*}"]).to_string(),
        "invalid value at `a/0` for `%{file:a/*}`: found null, expected a string, number, or boolean"
    );
}

#[test]
fn a_matched_path_through_a_key_with_a_slash_is_an_error() {
    let value = json!({"files": {"src/main.rs": "x", "lib": "y"}});
    let error = lookup_error(value.clone(), &["%{file:files/*/*}"]);
    assert_eq!(error.kind, LookupErrorKind::SeparatorInKey);
    assert_eq!(loc(&error), "files/\"src/main.rs\"");

    // The key is fine where no match passes through it.
    assert_eq!(commands(value, &["%{file:files/lib}"]), lines(&[&["y"]]));
}

#[test]
fn a_globstar_capture_is_the_spanned_path() {
    let value = json!({
        "a": {"t": "ta", "x": {"t": "tax"}},
        "b": {"t": "tb"}
    });
    assert_eq!(
        commands(value.clone(), &["%{file:**/t}"]),
        lines(&[&["ta"], &["tax"], &["tb"]])
    );
    // A shared index pairs by the spanned path, so `a/x` only pairs with `a/x`.
    let value = json!({
        "a": {"t": "ta", "p": "pa"},
        "b": {"n": {"p": "pb", "t": "tb"}}
    });
    assert_eq!(
        argv(value, &["%i{file:**/t}", "%i{file:**/p}"], None).unwrap(),
        lines(&[&["ta", "pa"], &["tb", "pb"]])
    );
}

#[test]
fn a_root_star_uses_file_order() {
    assert_eq!(
        commands(json!({"zz": "1", "aa": "2"}), &["%{file:*}"]),
        lines(&[&["1"], &["2"]])
    );
}

#[test]
fn a_placeholder_ends_at_its_balanced_brace() {
    assert_eq!(
        commands(json!({"a": {"b": "1"}}), &["%{file:a/{b,c}}d}"]),
        lines(&[&["1d}"]])
    );
}

#[test]
fn a_globstar_keeps_file_order_when_a_nested_match_comes_first() {
    let value = json!({"a": {"name": "first"}, "name": "second"});
    assert_eq!(
        commands(value, &["%{file:**/name}"]),
        lines(&[&["first"], &["second"]])
    );
}

#[test]
fn key_and_value_selectors_share_an_axis_in_file_order() {
    let value = json!({
        "builds": {"musl": {"target": "arm"}, "gnu": {"target": "x86"}},
        "profiles": {"gnu": "dev", "musl": "release"}
    });
    let builds = [
        "%{file:builds/*/target|key}=%{file:builds/*/target}",
        "%{file:builds/*/target}",
    ];
    assert_eq!(
        commands(value.clone(), &builds),
        lines(&[&["musl=arm", "arm"], &["gnu=x86", "x86"]])
    );

    let paired = [
        "%i{file:builds/*/target|key}=%i{file:builds/*/target}",
        "%i{file:builds/*/target}",
        "%i{file:profiles/*}",
    ];
    assert_eq!(
        commands(value.clone(), &paired),
        lines(&[&["musl=arm", "arm", "release"], &["gnu=x86", "x86", "dev"]])
    );
    let crossed = [
        "%i{file:builds/*/target|key}=%i{file:builds/*/target}",
        "%i{file:builds/*/target}",
        "%j{file:profiles/*}",
    ];
    assert_eq!(
        commands(value, &crossed),
        lines(&[
            &["musl=arm", "arm", "dev"],
            &["musl=arm", "arm", "release"],
            &["gnu=x86", "x86", "dev"],
            &["gnu=x86", "x86", "release"],
        ])
    );
}

#[test]
fn key_selectors_render_array_indices_and_constant_object_keys() {
    assert_eq!(
        commands(
            json!({"items": ["apple", "pear"], "labels": {"only": true}}),
            &[
                "%{file:items/*|key}:%{file:items/*}",
                "%{file:labels/{only,other}|key}"
            ]
        ),
        lines(&[&["0:apple", "only"], &["1:pear", "only"]])
    );
}

#[test]
fn an_escaped_bar_is_a_literal_key() {
    assert_eq!(
        commands(
            json!({"a|key": "bar", "k:name": "colon"}),
            &[r"%{file:a\|key}", "%{file:k:name}"]
        ),
        lines(&[&["bar", "colon"]])
    );
}

#[test]
fn key_selectors_require_scalar_terminal_values() {
    assert_eq!(
        lookup_error(json!({"items": {"a": {}}}), &["%{file:items/*|key}"]).kind,
        LookupErrorKind::NotScalar(Found::Object {
            len: 0,
            first_key: None
        })
    );
}

#[test]
fn matching_a_container_says_what_was_found_and_how_to_select_inside_it() {
    for (value, word, expected) in [
        (
            json!({"hello": ["World", "Brazil"]}),
            "%{file:hello}",
            "invalid value at `hello` for `%{file:hello}`: found an array of 2 elements, expected a string, number, or boolean\n  help: use `%{file:hello/*}` for each element, or `%{file:hello/0}` for the first",
        ),
        (
            json!({"server": {"host": "h", "port": 1}}),
            "%{file:server}",
            "invalid value at `server` for `%{file:server}`: found an object with 2 keys, expected a string, number, or boolean\n  help: use `%{file:server/*}` for each value, or `%{file:server/host}` for the first",
        ),
        (
            json!({"server": {"a*": 1}}),
            "%{file:server}",
            "invalid value at `server` for `%{file:server}`: found an object with 1 key, expected a string, number, or boolean\n  help: use `%{file:server/*}` for each value",
        ),
        (
            json!({"list": []}),
            "%{file:list}",
            "invalid value at `list` for `%{file:list}`: found an array of 0 elements, expected a string, number, or boolean",
        ),
    ] {
        assert_eq!(lookup_error(value, &[word]).to_string(), expected, "{word}");
    }
}

#[test]
fn other_colons_are_ordinary_key_characters() {
    assert_eq!(
        commands(
            json!({"a:b": "x", "K:x": "y", "key": {"c": "z"}}),
            &["%{file:a:b}", "%{file:K:x}", "%{file:key/c}"]
        ),
        lines(&[&["x", "y", "z"]])
    );
}

#[test]
fn value_selectors_keep_globstar_and_many_wildcards() {
    let value = json!({"a": {"b": {"target": "t1"}}});
    assert_eq!(
        commands(value.clone(), &["%{file:**/target}"]),
        lines(&[&["t1"]])
    );
    assert_eq!(commands(value, &["%{file:*/*/target}"]), lines(&[&["t1"]]));
}

#[test]
fn key_selectors_render_the_whole_matched_key() {
    let value = json!({"out": {"lib-b": 1, "bin-a": 2, "lib-a": 3}});
    assert_eq!(
        commands(value.clone(), &["%{file:out/lib-*|key}"]),
        lines(&[&["lib-b"], &["lib-a"]])
    );
    assert_eq!(
        commands(value.clone(), &["%{file:out/?ib-b|key}"]),
        lines(&[&["lib-b"]])
    );
    assert_eq!(
        commands(value, &["%{file:out/[bl]*-a|key}"]),
        lines(&[&["bin-a"], &["lib-a"]])
    );
}

#[test]
fn key_alternations_follow_file_order() {
    let value = json!({"builds": {
        "musl": {"target": "arm"},
        "gnu": {"target": "x86"}
    }});
    assert_eq!(
        commands(value, &["%{file:builds/{gnu,musl}/target|key}"]),
        lines(&[&["musl"], &["gnu"]])
    );
}

#[test]
fn key_selectors_do_not_form_their_own_axis() {
    let value = json!({"a": {"x": "1", "y": "2"}, "b": {"x": "3", "z": "4"}});
    assert!(matches!(
        expand_error(value, &["%i{file:a/*|key}", "%i{file:b/*}"], None),
        ExpandError::IndexMismatch { .. }
    ));
}

#[test]
fn keys_with_dots_and_spaces_are_one_argument() {
    assert_eq!(
        commands(json!({"m": {"a.b c": "v", "d": "w"}}), &["%{file:m/*|key}"]),
        lines(&[&["a.b c"], &["d"]])
    );
}

#[test]
fn patterns_with_the_same_segments_share_one_slot() {
    let document = json!({"a": {"x": "1", "y": "2"}});
    let expected = lines(&[&["echo", "1", "1"], &["echo", "2", "2"]]);

    assert_eq!(
        commands(document.clone(), &["echo", "%{file:a/*}", r"%{file:\a/*}"]),
        expected
    );
    assert_eq!(
        commands(document, &["echo", "%i{file:a/*}", r"%i{file:\a/*}"]),
        expected
    );
}

#[test]
fn an_escaped_star_selects_the_key_named_star_and_is_its_own_slot() {
    let document = json!({"a": {"*": "star", "x": "1"}});

    assert_eq!(
        commands(document.clone(), &["echo", r"%{file:a/\*}"]),
        lines(&[&["echo", "star"]])
    );
    // `a.\*` matches once, so it is a constant beside the varying `a.*`.
    assert_eq!(
        commands(document, &["echo", "%{file:a/*}", r"%{file:a/\*}"]),
        lines(&[&["echo", "star", "star"], &["echo", "1", "star"]])
    );
}

#[test]
fn a_shared_index_pairs_an_array_with_an_object_keyed_by_the_same_indices() {
    let value = json!({"target": {"1": "b", "0": "a"}, "profile": ["dev", "release"]});
    assert_eq!(
        argv(value, &["%i{file:target/*}", "%i{file:profile/*}"], None).unwrap(),
        lines(&[&["b", "release"], &["a", "dev"]])
    );
}

#[test]
fn a_zero_level_globstar_and_an_empty_key_are_different_captures() {
    let value = json!({
        "a": {"t": 1, "": {"t": 2}},
        "b": {"t": 3, "": {"t": 4}}
    });
    assert_eq!(
        argv(value, &["%i{file:a/**/t}", "%i{file:b/**/t}"], None).unwrap(),
        lines(&[&["1", "3"], &["2", "4"]])
    );
}

#[test]
fn a_key_selector_renders_an_empty_key() {
    assert_eq!(
        commands(json!({"": "x", "y": "z"}), &["%{file:*|key}"]),
        lines(&[&[""], &["y"]])
    );
}

#[test]
fn a_negated_class_stays_inside_one_key() {
    let value = json!({"a": {"b": "nested"}, "acb": "ok"});
    assert_eq!(commands(value, &["%{file:a[!x]b}"]), lines(&[&["ok"]]));
}

/// Distinct patterns that each compile alone but are too large to match
/// together, each short enough to be one command-line argument.
fn oversized_words() -> Vec<String> {
    (0..8)
        .map(|index| format!("%{{file:k{index}/{}}}", "[!a]".repeat(30_000)))
        .collect()
}

#[test]
fn patterns_too_large_to_match_together_are_an_expand_error() {
    let words = oversized_words();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let ExpandError::PatternsTooLarge { patterns } = expand_error(json!({}), &words, None) else {
        panic!("expected PatternsTooLarge");
    };
    assert_eq!(patterns.len(), 8);
    assert!(patterns[0].starts_with("file:k0/[!a]"));
}

fn without_file(words: &[&str], order: Option<&Order>) -> Result<Vec<Vec<String>>, Error> {
    let template = Template::parse(words).unwrap();
    Expander::new(&template)
        .order(order)
        .expand()
        .map(|commands| {
            commands
                .into_iter()
                .map(|command| command.words().to_vec())
                .collect()
        })
}

#[test]
fn an_inline_list_needs_no_file() {
    assert_eq!(
        without_file(&["cargo", "%{fmt,clippy}"], None).unwrap(),
        lines(&[&["cargo", "fmt"], &["cargo", "clippy"]])
    );
}

#[test]
fn a_file_placeholder_without_a_file_is_an_error() {
    assert!(matches!(
        without_file(&["%{a,b}", "%{file:x}"], None),
        Err(Error::Expand(ExpandError::MissingSource { placeholder })) if placeholder == "%{file:x}"
    ));
}

#[test]
fn a_missing_file_error_names_the_placeholder_with_its_index() {
    assert!(matches!(
        without_file(&["%i{a,b}", "%j{file:x}"], None),
        Err(Error::Expand(ExpandError::MissingSource { placeholder })) if placeholder == "%j{file:x}"
    ));
}

#[test]
fn equal_inline_lists_share_an_axis() {
    assert_eq!(
        without_file(&["echo", "%{fmt,clippy}", "%{fmt,clippy}.log"], None).unwrap(),
        lines(&[
            &["echo", "fmt", "fmt.log"],
            &["echo", "clippy", "clippy.log"]
        ])
    );
    assert!(matches!(
        without_file(&["%{a,b}", "%{b,a}"], None),
        Err(Error::Expand(ExpandError::IndexRequired { .. }))
    ));
}

#[test]
fn an_inline_list_expands_like_shell_braces() {
    assert_eq!(
        without_file(&[r"%{a-{x,{y,z\,}},b}"], None).unwrap(),
        lines(&[&["a-x"], &["a-y"], &["a-z,"], &["b"]])
    );
    assert_eq!(
        without_file(&["%{{a,b}-{x,y}}"], None).unwrap(),
        lines(&[&["a-x"], &["a-y"], &["b-x"], &["b-y"]])
    );
}

#[test]
fn a_shared_index_pairs_file_axes_by_key_and_lists_by_position() {
    let value = json!({
        "a": {"linux": "a-linux", "mac": "a-mac"},
        "b": {"mac": "b-mac", "linux": "b-linux"}
    });
    assert_eq!(
        argv(
            value.clone(),
            &["%i{fast,slow}", "%i{file:a/*}", "%i{file:b/*}"],
            None
        )
        .unwrap(),
        lines(&[&["fast", "a-linux", "b-linux"], &["slow", "a-mac", "b-mac"]])
    );
    assert_eq!(
        expand_error(value, &["%i{fast,slow,extra}", "%i{file:a/*}"], None),
        ExpandError::IndexMismatch {
            index: index('i'),
            first: "%i{file:a/*}".to_owned(),
            other: "%i{fast,slow,extra}".to_owned(),
        }
    );
}

#[test]
fn a_shared_index_pairs_lists_by_position_without_a_file_axis() {
    assert_eq!(
        without_file(&["%i{a,b}", "%i{x,y}"], None).unwrap(),
        lines(&[&["a", "x"], &["b", "y"]])
    );
    assert_eq!(
        without_file(&["%i{a,b}", "%j{x,y}"], None).unwrap(),
        lines(&[&["a", "x"], &["a", "y"], &["b", "x"], &["b", "y"]])
    );
}

fn ordered(words: &[&str], order: &str) -> Result<Vec<Vec<String>>, Error> {
    without_file(words, Some(&order.parse().unwrap()))
}

#[test]
fn a_shared_index_pairs_and_different_indices_cross() {
    assert_eq!(
        without_file(&["%i{a,b}", "%j{x,y}", "%i{1,2}"], None).unwrap(),
        lines(&[
            &["a", "x", "1"],
            &["a", "y", "1"],
            &["b", "x", "2"],
            &["b", "y", "2"],
        ])
    );
}

#[test]
fn equal_values_under_different_indices_cross() {
    assert_eq!(
        without_file(&["%i{a,b}", "%j{a,b}"], None).unwrap(),
        lines(&[&["a", "a"], &["a", "b"], &["b", "a"], &["b", "b"]])
    );
}

#[test]
fn an_order_names_the_outermost_index_first() {
    let words = ["%i{Hi,Hello}", "%j{World,Brazil}"];
    let default = lines(&[
        &["Hi", "World"],
        &["Hi", "Brazil"],
        &["Hello", "World"],
        &["Hello", "Brazil"],
    ]);
    assert_eq!(without_file(&words, None).unwrap(), default);
    assert_eq!(ordered(&words, "ij").unwrap(), default);
    assert_eq!(
        ordered(&words, "ji").unwrap(),
        lines(&[
            &["Hi", "World"],
            &["Hello", "World"],
            &["Hi", "Brazil"],
            &["Hello", "Brazil"],
        ])
    );
}

#[test]
fn an_order_keeps_each_index_paired() {
    let value = json!({"t": {"x": "tx", "y": "ty"}, "p": {"y": "py", "x": "px"}});
    let template = Template::parse(["%i{file:t/*}", "%j{1,2}", "%i{file:p/*}"]).unwrap();
    let order: Order = "ji".parse().unwrap();
    let rows: Vec<Vec<String>> = Expander::new(&template)
        .source(&value)
        .order(&order)
        .expand()
        .unwrap()
        .iter()
        .map(|row| row.words().to_vec())
        .collect();
    assert_eq!(
        rows,
        lines(&[
            &["tx", "1", "px"],
            &["ty", "1", "py"],
            &["tx", "2", "px"],
            &["ty", "2", "py"],
        ])
    );
}

#[test]
fn an_order_must_name_exactly_the_template_indices() {
    let words = ["%i{a,b}", "%j{x,y}"];
    let missing = ordered(&words, "j").unwrap_err();
    assert!(matches!(
        &missing,
        Error::Expand(ExpandError::OrderMismatch { order, indices })
            if order.to_string() == "j" && *indices == [index('i'), index('j')]
    ));
    assert_eq!(
        missing.to_string(),
        "the order `j` must name each of the template's indices `ij` once"
    );
    assert!(matches!(
        ordered(&words, "ijk"),
        Err(Error::Expand(ExpandError::OrderMismatch { .. }))
    ));
    assert!(matches!(
        ordered(&words, "ik"),
        Err(Error::Expand(ExpandError::OrderMismatch { .. }))
    ));
}

#[test]
fn an_order_is_checked_even_when_nothing_varies_together() {
    // `k` labels only a constant, yet it is one of the template's indices.
    assert!(matches!(
        ordered(&["%i{a,b}", "%k{file:x}"], "i"),
        Err(Error::Expand(ExpandError::OrderMismatch { .. }))
    ));
    assert_eq!(
        ordered(&["%i{a,b}"], "i").unwrap(),
        lines(&[&["a"], &["b"]])
    );
    assert_eq!(
        ordered(&["echo"], "i").unwrap_err().to_string(),
        "the order `i` names indices, but the template has none"
    );
}

#[test]
fn an_index_that_labels_only_constants_adds_no_axis() {
    let value = json!({"one": {"x": "1"}, "many": ["a", "b"]});
    assert_eq!(
        argv(
            value,
            &["%i{file:one/*}", "%j{file:many/*}", "%{c,d}"],
            None
        )
        .unwrap_err()
        .to_string(),
        "two or more varying placeholders need an index, as in `%i{...}` and `%j{...}`: `%{c,d}`"
    );
    let value = json!({"one": {"x": "1"}, "many": ["a", "b"]});
    assert_eq!(
        argv(
            value,
            &["%i{file:one/*}", "%j{file:many/*}"],
            Some(&"ji".parse().unwrap())
        )
        .unwrap(),
        lines(&[&["1", "a"], &["1", "b"]])
    );
}

#[test]
fn a_shared_index_rejects_lists_of_different_lengths() {
    let error = without_file(&["%i{a,b}", "%i{x,y,z}"], None).unwrap_err();
    assert!(matches!(
        &error,
        Error::Expand(ExpandError::IndexMismatch { index: i, first, other })
            if *i == index('i') && first == "%i{a,b}" && other == "%i{x,y,z}"
    ));
    assert_eq!(
        error.to_string(),
        "index `i` cannot pair `%i{a,b}` and `%i{x,y,z}`: they do not match the same keys or indices"
    );
}

#[test]
fn a_key_selector_takes_an_index() {
    let value = json!({"builds": {"musl": "arm", "gnu": "x86"}});
    assert_eq!(
        argv(
            value,
            &["%i{file:builds/*|key}", "%j{-O0,-O2}"],
            Some(&"ji".parse().unwrap())
        )
        .unwrap(),
        lines(&[
            &["musl", "-O0"],
            &["gnu", "-O0"],
            &["musl", "-O2"],
            &["gnu", "-O2"]
        ])
    );
}
