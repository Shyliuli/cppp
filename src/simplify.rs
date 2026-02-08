use fancy_regex::Regex;

use crate::types::*;

/// Simplifies verbose C++ template types in diagnostic messages.
///
/// For example, `std::__cxx11::basic_string<char, std::char_traits<char>,
/// std::allocator<char>>` becomes simply `std::string`.
pub struct TypeSimplifier {
    rules: Vec<(Regex, String)>,
}

impl TypeSimplifier {
    pub fn new() -> Self {
        let rules = vec![
            // std::string (full form with traits + allocator)
            (
                r"std::(__cxx11::)?basic_string<char,\s*std::char_traits<char>,\s*std::allocator<char>\s*>",
                "std::string",
            ),
            // std::wstring (full form)
            (
                r"std::(__cxx11::)?basic_string<wchar_t,\s*std::char_traits<wchar_t>,\s*std::allocator<wchar_t>\s*>",
                "std::wstring",
            ),
            // std::string (short form — g++ sometimes omits traits/allocator)
            (
                r"std::(__cxx11::)?basic_string<char>",
                "std::string",
            ),
            // std::wstring (short form)
            (
                r"std::(__cxx11::)?basic_string<wchar_t>",
                "std::wstring",
            ),
            // std::vector<T>
            (
                r"std::vector<([^,>]+),\s*std::allocator<\1>\s*>",
                "std::vector<$1>",
            ),
            // std::set<T>
            (
                r"std::set<([^,>]+),\s*std::less<\1>,\s*std::allocator<\1>\s*>",
                "std::set<$1>",
            ),
            // std::map<K, V>
            (
                r"std::map<([^,>]+),\s*([^,>]+),\s*std::less<\1>,\s*std::allocator<std::pair<const\s+\1,\s*\2>\s*>\s*>",
                "std::map<$1, $2>",
            ),
            // std::unique_ptr<T>
            (
                r"std::unique_ptr<([^,>]+),\s*std::default_delete<\1>\s*>",
                "std::unique_ptr<$1>",
            ),
            // std::unordered_map<K, V>
            (
                r"std::unordered_map<([^,>]+),\s*([^,>]+),\s*std::hash<\1>,\s*std::equal_to<\1>,\s*std::allocator<std::pair<const\s+\1,\s*\2>\s*>\s*>",
                "std::unordered_map<$1, $2>",
            ),
            // Strip __cxx11 namespace prefix
            (r"std::__cxx11::", "std::"),
        ];

        let rules = rules
            .into_iter()
            .map(|(pattern, replacement)| {
                (Regex::new(pattern).unwrap(), replacement.to_string())
            })
            .collect();

        Self { rules }
    }

    /// Simplify verbose C++ template types in a single string.
    ///
    /// Iterates all rules up to 10 rounds until no further changes occur,
    /// which handles nested template simplifications.
    pub fn simplify(&self, text: &str) -> String {
        let mut result = text.to_string();
        for _ in 0..10 {
            let prev = result.clone();
            for (pattern, replacement) in &self.rules {
                result = pattern.replace_all(&result, replacement.as_str()).to_string();
            }
            if result == prev {
                break;
            }
        }
        result
    }

    /// Apply type simplification to all messages in a list of diagnostic groups.
    pub fn simplify_groups(&self, groups: Vec<DiagnosticGroup>) -> Vec<DiagnosticGroup> {
        groups
            .into_iter()
            .map(|mut group| {
                group.contexts = group
                    .contexts
                    .into_iter()
                    .map(|c| self.simplify(&c))
                    .collect();
                group.primary.message = self.simplify(&group.primary.message);
                group.notes = group
                    .notes
                    .into_iter()
                    .map(|mut note| {
                        note.message = self.simplify(&note.message);
                        note
                    })
                    .collect();
                group
            })
            .collect()
    }
}
