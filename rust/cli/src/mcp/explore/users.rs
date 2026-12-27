// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! Questions for the callers of one symbol. The list of them is the answer. Source of the
//! symbols around it costs twenty times as much, and agents searched again after it.
use super::{paths, seeds::precise, text::regex};
use freecg_overlay::catalog::Catalog;

/// The symbol whose callers a query asks for, and nothing else.
fn asked(query: &str) -> Option<&str> {
    // These ask for an explanation or a change, which needs source.
    if regex!(r"(?i)\b(how|why|explain|change|changing|add|adding|fix|implement|rename|remove|replace|refactor)\b").is_match(query) {
        return None;
    }
    let after = regex!(
        r"(?i)\b(?:who calls|callers? (?:of|for)|(?:which|what|who|every|each|all|any|list|find|functions?|methods?|places?|code)\b[^.?!]*?\bcalls?(?: to)?)\s+(?:the )?(?:function |method )?`?([\w$]+(?:(?:::|[.#])[\w$]+)*)"
    );
    let before = regex!(
        r"(?i)`?([\w$]+(?:(?:::|[.#])[\w$]+)*)(?:\(\))?`?(?:,| and)? (?:(?:its|direct|all) )*callers?\b"
    );
    let name = |r: &regex::Regex| Some(r.captures(query)?.get(1)?.as_str());
    let name = name(after)
        .filter(|n| !matches!(*n, "this" | "it" | "an" | "a"))
        .or_else(|| name(before))?;
    let last = |name: &str| name.rsplit(['.', ':', '#']).next().map(str::to_owned);
    // With a second symbol the question is about both.
    let words = regex!(r"[\w$]+(?:(?:::|[.#])[\w$]+)*").find_iter(query);
    let plain = regex!(
        r"^(Which|Who|What|Where|Every|Each|List|Find|Show|Give|Return|Include|Exclude|Leave|Look|Only|Also|All|The)$"
    );
    let mut names = words
        .map(|w| w.as_str())
        .filter(|w| precise(w) && !plain.is_match(w));
    let other = names.any(|w| last(w) != last(name));
    (!other).then_some(name)
}

/// The symbol, and the file that the query names with it.
pub fn of(catalog: &Catalog, query: &str) -> Option<(String, Option<String>)> {
    let files = catalog.files().iter().map(|f| f.path.as_str());
    let (paths, rest) = paths::take(files, query);
    let name = asked(&rest)?;
    match paths.as_slice() {
        [] => Some((name.into(), None)),
        [one] => Some((name.into(), Some(one.file.clone()))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::asked;

    #[test]
    fn finds_the_symbol_whose_callers_are_wanted() {
        for (query, name) in [
            ("Which functions call Shop.keepOrder?", "Shop.keepOrder"),
            (
                "Which functions and methods in this project call `bar`, declared in ?",
                "bar",
            ),
            (
                "Every caller of Table::addColumn, including tests",
                "Table::addColumn",
            ),
            ("keepOrder callers who calls this method", "keepOrder"),
            (
                "Shop.keepOrder and its callers including tests",
                "Shop.keepOrder",
            ),
            ("who calls the keepOrder", "keepOrder"),
            (
                "Every caller of Shop.keepOrder including inherited this.keepOrder",
                "Shop.keepOrder",
            ),
        ] {
            assert_eq!(asked(query), Some(name), "{query}");
        }
    }

    #[test]
    fn leaves_other_questions_alone() {
        for query in [
            "How does keepOrder call the store?",
            "What must I change in keepOrder and its callers?",
            "Which functions call keepOrder and sendMail",
            "keepOrder sendMail",
            "What does keepOrder call?",
            "the callers of an endpoint need a token: where is that checked in checkToken",
        ] {
            assert_eq!(asked(query), None, "{query}");
        }
    }
}
