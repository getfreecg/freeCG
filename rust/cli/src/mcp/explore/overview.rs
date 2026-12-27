// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! The text at the top of a file that explains how something works. Without it, an agent that
//! asked how it works opens the file anyway.
use super::{
    super::tools::Outcome,
    excerpt::Excerpt,
    graph::{Graph, Source},
    rank::{about_tests, low_value},
    text::regex,
};
use freecg_overlay::catalog::Topic;

/// Files that are looked at, best first.
const FILES: usize = 60;
/// A shorter text says little.
const LEAST: u32 = 25;
/// The text must have this share of the words of the question, by their rarity.
const COVERS: f64 = 0.5;
/// Lines that are looked at together.
const WINDOW: u32 = 8;
/// Such lines are worth their room from this share on.
const POOR: f64 = 0.1;
/// What a passage must have in all, so that a few words by chance are none.
const GOOD: f64 = 0.8;
/// The most of an answer that it takes.
const SHARE: usize = 4;

pub struct Overview {
    pub file: String,
    pub lines: (u32, u32),
}

/// Whether a question wants an explanation, and not a place to change.
pub fn asks_how(query: &str) -> bool {
    let how = regex!(
        r"(?i-u:\b(how\s+(do|does|did|is|are)|what\s+happens|explain|describe|overview|architecture)\b)"
    );
    how.is_match(query)
}

/// The last line of the comment that a file starts with, or 0.
fn head(source: &Source) -> u32 {
    let mut last = 0;
    let mut closing: Option<&str> = None;
    for line in 1..=source.lines() as u32 {
        let text = source.cut(line, line).trim();
        if let Some(end) = closing {
            last = line;
            if text.contains(end) {
                closing = None;
            }
            continue;
        }
        if text.is_empty() {
            continue;
        }
        let quoted = ["\"\"\"", "r\"\"\"", "'''"]
            .iter()
            .find(|q| text.starts_with(*q));
        let blocks = [
            ("/*", "*/"),
            ("<!--", "-->"),
            ("(*", "*)"),
            ("{-", "-}"),
            ("/-", "-/"),
        ];
        let block = blocks.iter().find(|(start, _)| text.starts_with(start));
        if let Some(quote) = quoted {
            let end = quote.trim_start_matches('r');
            if !text[quote.len()..].contains(end) {
                closing = Some(end);
            }
        } else if let Some((start, end)) = block {
            if !text[start.len()..].contains(end) {
                closing = Some(end);
            }
        } else {
            let include = ["#include", "#if", "#define", "#pragma", "#["];
            let comment = ["//", "#", "--", ";;", "%"]
                .iter()
                .any(|c| text.starts_with(c));
            if !comment || include.iter().any(|c| text.starts_with(c)) {
                break;
            }
        }
        last = line;
    }
    last
}

/// The best passage of such a text, within `room`, and how well it fits.
fn best(topic: &Topic, excerpt: &Excerpt, room: usize) -> Option<(f64, (u32, u32))> {
    let last = head(&excerpt.source);
    if last < LEAST {
        return None;
    }
    let all: f64 = topic.words.iter().map(|w| w.1).sum();
    let lines = topic.lines(&excerpt.source.text);
    let share = |first: u32, last: u32| {
        let mut has = vec![false; topic.words.len()];
        let inside = lines.iter().filter(|(l, _)| (first..=last).contains(l));
        inside.for_each(|(_, word)| has[*word] = true);
        let found = topic.words.iter().zip(has).filter(|(_, has)| *has);
        found.map(|(w, _)| w.1).sum::<f64>() / all.max(f64::MIN_POSITIVE)
    };
    if share(1, last) < COVERS {
        return None;
    }
    let steps: Vec<(u32, u32, f64)> = (1..=last)
        .step_by(WINDOW as usize)
        .map(|first| (first, last.min(first + WINDOW - 1)))
        .map(|(first, last)| (first, last, share(first, last)))
        .collect();
    // One passage that can be read through says more than the same lines from many places.
    let mut most: Option<(f64, (u32, u32))> = None;
    for from in 0..steps.len() {
        let (mut left, mut fit) = (room, 0.0);
        for (first, last, share) in &steps[from..] {
            let cost = excerpt.cost(*first, *last);
            if cost > left {
                break;
            }
            left -= cost;
            // Lines without a word of the question cost room.
            fit += share - POOR;
            if most.is_none_or(|(best, _)| fit > best) {
                most = Some((fit, (steps[from].0, *last)));
            }
        }
    }
    most.filter(|(fit, _)| *fit >= GOOD)
}

pub fn find(g: &Graph, query: &str, topic: &Topic, total: usize) -> Outcome<Option<Overview>> {
    if !asks_how(query) || topic.words.len() < 3 {
        return Ok(None);
    }
    let mut found: Option<(f64, Overview)> = None;
    for (file, score) in topic.files.iter().take(FILES) {
        g.check()?;
        if g.last(file) || (low_value(file) && !about_tests(query)) {
            continue;
        }
        let excerpt = Excerpt::new(g.source(file)?);
        let Some((fit, lines)) = best(topic, &excerpt, total / SHARE) else {
            continue;
        };
        let fit = fit * score;
        if found.as_ref().is_none_or(|(most, _)| fit > *most) {
            let file = file.clone();
            found = Some((fit, Overview { file, lines }));
        }
    }
    Ok(found.map(|(_, overview)| overview))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_comment_of_a_file_ends_at_its_code() {
        for (text, last) in [
            ("//! a\n//!\n//! b\n\nuse c;\n", 3),
            ("// Licence\n\n/*\nabout\n*/\nint a;\n", 5),
            (
                "#!/usr/bin/env python\n\"\"\"About\n\nit.\n\"\"\"\nimport a\n",
                5,
            ),
            ("\"\"\"Short.\"\"\"\nimport a\n", 1),
            ("// a\n#include <b>\n", 1),
            ("fn a() {}\n// b\n", 0),
        ] {
            assert_eq!(head(&Source::new(text.into())), last, "{text}");
        }
    }

    #[test]
    fn only_questions_for_an_explanation() {
        for query in [
            "How does a run end?",
            "explain the queue",
            "What happens on a push?",
        ] {
            assert!(asks_how(query), "{query}");
        }
        for query in [
            "A push fails after a retry",
            "show parcels",
            "Runner.run Queue",
        ] {
            assert!(!asks_how(query), "{query}");
        }
    }
}
