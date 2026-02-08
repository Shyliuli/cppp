use regex::Regex;
use std::sync::LazyLock;

use crate::i18n;
use crate::types::*;

static RE_NO_MATCHING_FUNC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"no matching function for call to '(.+?)'").unwrap());

static RE_CANNOT_CONVERT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:cannot|could not) convert '(.+?)' to '(.+?)'").unwrap());

// Also matches "could not convert 'x' from 'T1' to 'T2'"
static RE_COULD_NOT_CONVERT_FROM: LazyLock<Regex> =
    LazyLock::new(|| {
        Regex::new(r"could not convert '(.+?)' from '(.+?)' to '(.+?)'").unwrap()
    });

static RE_NOT_DECLARED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"'(.+?)' was not declared in this scope").unwrap());

// "did you mean 'X'?" can appear in the error message itself
static RE_DID_YOU_MEAN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"did you mean '(.+?)'\?").unwrap());

static RE_EXPECTED_BEFORE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"expected '(.+?)' before '(.+?)'").unwrap());

static RE_SUGGESTED_ALT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"suggested alternative: '(.+?)'").unwrap());

pub fn rewrite_groups(groups: &mut Vec<DiagnosticGroup>, lang: Lang) {
    for group in groups.iter_mut() {
        let msg = &group.primary.message;

        if let Some(caps) = RE_NO_MATCHING_FUNC.captures(msg) {
            let func_name = &caps[1];
            let candidate_info: String = group
                .notes
                .iter()
                .map(|n| n.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            group.primary.message =
                i18n::no_matching_function(lang, func_name, "", &candidate_info);
        } else if let Some(caps) = RE_COULD_NOT_CONVERT_FROM.captures(msg) {
            // "could not convert 'x' from 'T1' to 'T2'"
            let from_type = caps[2].to_string();
            let to_type = caps[3].to_string();
            group.primary.message =
                i18n::cannot_convert(lang, &from_type, &to_type, "");
        } else if let Some(caps) = RE_CANNOT_CONVERT.captures(msg) {
            let from_type = caps[1].to_string();
            let to_type = caps[2].to_string();
            group.primary.message =
                i18n::cannot_convert(lang, &from_type, &to_type, "");
        } else if let Some(caps) = RE_NOT_DECLARED.captures(msg) {
            let name = caps[1].to_string();
            // Check notes for "suggested alternative"
            let suggestion = group
                .notes
                .iter()
                .find_map(|n| {
                    RE_SUGGESTED_ALT
                        .captures(&n.message)
                        .map(|c| c[1].to_string())
                })
                // Also check the primary message for "did you mean 'X'?"
                .or_else(|| {
                    RE_DID_YOU_MEAN
                        .captures(msg)
                        .map(|c| c[1].to_string())
                });
            group.primary.message =
                i18n::not_declared(lang, &name, suggestion.as_deref());
        } else if let Some(caps) = RE_EXPECTED_BEFORE.captures(msg) {
            let expected = &caps[1];
            let before = &caps[2];
            group.primary.message =
                i18n::expected_before(lang, expected, before);
        }
    }
}
