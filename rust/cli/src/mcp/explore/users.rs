// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! Questions for the callers of one symbol. The list of them is the answer. Source of the
//! symbols around it costs twenty times as much, and agents searched again after it.
use super::{
    paths,
    seeds::precise,
    text::{opens_question, regex, spelled},
};
use freecg_overlay::catalog::Catalog;

/// The symbol whose callers a query asks for, and nothing else.
fn asked(query: &str) -> Option<&str> {
    // These ask for an explanation or a change, which needs source.
    let more = regex!(
        r"(?i)\b(how|why|explain|chang(e|es|ing)|add(ing)?|fix|implement|rename|remove|replace|refactor)\b"
    );
    if more.is_match(query) {
        return None;
    }
    let word = regex!(r"[\w$]+(?:(?:::|[.#])[\w$]+)*");
    let last = |name: &'_ str| name.rsplit(['.', ':', '#']).next().map(str::to_owned);
    // Names of code. A word that opens a sentence is spelled like a type.
    let mut names = Vec::new();
    for w in word.find_iter(query) {
        let opens = matches!(
            query[..w.start()].trim_end().chars().last(),
            None | Some('.' | '?' | '!' | ':')
        );
        let prose = opens || opens_question(query, w.as_str());
        if spelled(w.as_str()) || precise(w.as_str()) && !prose {
            names.push(w);
        }
    }
    // With a second symbol the question is about both.
    if names
        .iter()
        .any(|w| last(w.as_str()) != last(names[0].as_str()))
    {
        return None;
    }
    let verb = regex!(
        r"(?i)\b(?:who calls|(?:which|what|every|each|all|any|list|find|functions?|methods?|places?|code)\b[^?!]*?\bcall(?:s|ing)?(?: to)?)\s+(?:the )?(?:exact )?(?:function |method )?`?"
    );
    let after = verb.find(query).map(|v| v.end());
    let noun =
        regex!(r"(?i)\bcallers?\b").is_match(query) && !regex!(r"(?i)\bwhere\b").is_match(query);
    if let Some(longest) = names.iter().max_by_key(|w| {
        let own = w.as_str().starts_with("this.") || w.as_str().starts_with("self.");
        (!own, w.len())
    }) {
        // `What does a call?` asks for the opposite.
        let wanted = noun || after.is_some_and(|at| names.iter().any(|w| w.start() >= at));
        return wanted.then_some(longest.as_str());
    }
    // A plain word is a name only in its place.
    let plain = after.and_then(|at| word.find_at(query, at).filter(|w| w.start() == at));
    let of = regex!(r"(?i)\bcallers? (?:of|for) (?:the )?`?([\w$]+)");
    let own = regex!(r"(?i)^`?([\w$]+)`? callers?\b");
    let name = plain.map(|w| w.as_str());
    let name = name.or_else(|| Some(of.captures(query)?.get(1)?.as_str()));
    name.or_else(|| Some(own.captures(query)?.get(1)?.as_str()))
        .filter(|n| !matches!(*n, "this" | "it" | "an" | "a"))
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
                "Shop.keepOrder callers who calls keepOrder",
                "Shop.keepOrder",
            ),
            (
                "Find every function under src calling keepOrder. Include aliases",
                "keepOrder",
            ),
            (
                "Which methods call the exact Shop.keepOrder? Show paths and call sites.",
                "Shop.keepOrder",
            ),
            ("All incoming calls to bar declared below src", "bar"),
            (
                "keepOrder callers of declaration in including tests",
                "keepOrder",
            ),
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
            "Which functions does keepOrder call",
            "keepOrder callers Shop",
            "the callers of an endpoint need a token: where is that checked in checkToken",
        ] {
            assert_eq!(asked(query), None, "{query}");
        }
    }
}
