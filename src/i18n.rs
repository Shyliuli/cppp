use crate::types::Lang;

/// Produce a human-friendly message for "no matching function" errors.
pub fn no_matching_function(
    lang: Lang,
    func_name: &str,
    provided_types: &str,
    candidate_info: &str,
) -> String {
    match lang {
        Lang::Zh => format!(
            "函数 `{func_name}` 不接受参数类型 `{provided_types}`，\
             候选函数期望：{candidate_info}"
        ),
        Lang::En => format!(
            "function `{func_name}` does not accept argument types \
             `{provided_types}`, candidates expect: {candidate_info}"
        ),
    }
}

/// Produce a human-friendly message for type-conversion errors.
pub fn cannot_convert(lang: Lang, from_type: &str, to_type: &str, context: &str) -> String {
    match lang {
        Lang::Zh => {
            let base = format!("无法将 `{from_type}` 转换为 `{to_type}`");
            if context.is_empty() {
                base
            } else {
                format!("{base}（{context}）")
            }
        }
        Lang::En => {
            let base = format!("cannot convert `{from_type}` to `{to_type}`");
            if context.is_empty() {
                base
            } else {
                format!("{base} ({context})")
            }
        }
    }
}

/// Produce a human-friendly message for "not declared in this scope" errors.
pub fn not_declared(lang: Lang, name: &str, suggestion: Option<&str>) -> String {
    match lang {
        Lang::Zh => {
            let base = format!("`{name}` 未在此作用域中声明");
            match suggestion {
                Some(s) => format!("{base}，你是否想用 `{s}`？"),
                None => base,
            }
        }
        Lang::En => {
            let base = format!("`{name}` is not declared in this scope");
            match suggestion {
                Some(s) => format!("{base}, did you mean `{s}`?"),
                None => base,
            }
        }
    }
}

/// Produce a human-friendly message for "expected X before Y" errors.
pub fn expected_before(lang: Lang, expected: &str, before: &str) -> String {
    match lang {
        Lang::Zh => format!("在 `{before}` 之前缺少 `{expected}`"),
        Lang::En => format!("missing `{expected}` before `{before}`"),
    }
}
