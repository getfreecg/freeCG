// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! The parts of a file that fit a question best. A short function is one part. A long one is
//! cut into windows, since what matters is seldom at its start.
use super::{
    excerpt::{tests_from, Excerpt},
    graph::{callable, Source},
};
use freecg_overlay::catalog::{Symbol, Topic};
use std::{cmp::Reverse, collections::HashMap, rc::Rc};

/// A function of so many lines is one part.
const WHOLE: u32 = 40;
/// Lines of a part of longer code. The next one starts in its middle.
const WINDOW: u32 = 24;
/// Longer parts have more words, which costs them a little.
const LENGTH: f64 = 0.1;
/// A word that every part of the file has counts half.
const COMMON: f64 = 0.5;
/// Room for the marker of a gap.
const GAP: usize = 70;
/// Room for the heading of a file.
const FILE: usize = 150;
/// No part is added when there is less room.
const LEAST: usize = 100;
/// The first files have at least one part, of this size.
const KEPT: usize = 10;
/// Room of the answer for each of them.
const SHARE: usize = 1900;
pub const SMALL: usize = 900;
/// A part counts less for each file before its own.
const LATER: f64 = 0.3;
/// A test next to the code counts less, unless the question is about tests.
const TEST: f64 = 0.3;

struct Part<'s> {
    start: u32,
    end: u32,
    of: Option<&'s Symbol>,
    /// Words of the question that it has, by their number.
    words: Vec<usize>,
    score: f64,
}

/// Cut a file into parts.
fn cut<'s>(symbols: &'s [Symbol], excerpt: &Excerpt) -> Vec<Part<'s>> {
    let last = excerpt.last();
    let mut functions: Vec<&Symbol> = (symbols.iter())
        .filter(|n| callable(&n.kind) && n.line > 0 && n.detail.end_line >= n.line)
        .collect();
    functions.sort_by_key(|n| (n.line, Reverse(n.detail.end_line)));
    let mut parts: Vec<Part> = Vec::new();
    let mut add = |mut start: u32, last: u32, of: Option<&'s Symbol>| {
        let short = last.saturating_sub(start) < WHOLE;
        while start <= last {
            let end = if short {
                last
            } else {
                last.min(start + WINDOW - 1)
            };
            parts.push(Part {
                start,
                end,
                of,
                words: vec![],
                score: 0.0,
            });
            start = if end == last {
                last + 1
            } else {
                start + WINDOW / 2
            };
        }
    };
    let mut line = 1;
    for n in functions {
        // A function inside of another is a part of it.
        if n.line < line {
            continue;
        }
        let first = excerpt.above(n.line).max(line);
        add(line, first - 1, None);
        add(first, n.detail.end_line.min(last), Some(n));
        line = n.detail.end_line + 1;
    }
    add(line, last, None);
    parts
}

/// A file that an answer can show.
pub struct File {
    pub path: String,
    pub symbols: Vec<Symbol>,
    pub source: Rc<Source>,
    /// How well it fits the question, up to 1.
    pub score: f64,
}

/// What an answer shows of a file.
pub struct Chosen<'s> {
    pub excerpt: Excerpt,
    /// The functions of the parts, best first.
    pub of: Vec<&'s Symbol>,
    used: usize,
}

impl<'s> Chosen<'s> {
    pub fn shows(&self) -> bool {
        self.used > 0
    }

    /// Add a part if it fits. The first of a file is cut rather than left out.
    fn add(&mut self, part: &Part<'s>, limit: usize) -> usize {
        let excerpt = &mut self.excerpt;
        let lines = excerpt.cost(part.start, part.end);
        let beside = excerpt.has(part.start - 1) || excerpt.has(part.end + 1);
        let more = lines + if beside { 0 } else { GAP } + if self.used == 0 { FILE } else { 0 };
        if lines == 0 || (self.used > 0 && more > limit) || limit < LEAST {
            return 0;
        }
        let mut end = part.end;
        if more > limit {
            while end > part.start
                && excerpt.cost(part.start, end) > limit.saturating_sub(GAP + FILE)
            {
                end -= 1;
            }
        }
        let mut used = more - lines + excerpt.cost(part.start, end);
        excerpt.show(part.start, end);
        if let Some(n) = part.of {
            // Says what the lines are in.
            used += excerpt.cost(n.line, n.line);
            excerpt.show(n.line, n.line);
            if !self.of.iter().any(|s| s.id == n.id) {
                self.of.push(n);
            }
        }
        let used = used.min(limit);
        self.used += used;
        used
    }
}

/// The best parts for the question and, if it asks for several things, for one of them.
fn combined<'s>(
    topic: &Topic,
    each: &[Topic],
    file: &'s File,
    excerpt: &Excerpt,
    tests: bool,
) -> Vec<Part<'s>> {
    let mut own = scored(topic, file, excerpt, tests);
    if each.is_empty() {
        return own;
    }
    let sum = |t: &Topic| {
        t.words
            .iter()
            .map(|w| w.1)
            .sum::<f64>()
            .max(f64::MIN_POSITIVE)
    };
    let mut gain: HashMap<u32, f64> = HashMap::new();
    for t in each {
        let fits = t.score(&file.path);
        for p in scored(t, file, excerpt, tests) {
            let best = gain.entry(p.start).or_default();
            *best = best.max(p.score / sum(t) * fits);
        }
    }
    let all = sum(topic);
    for p in &mut own {
        p.score += all * gain.get(&p.start).copied().unwrap_or(0.0);
    }
    own.sort_by(|a, b| b.score.total_cmp(&a.score));
    own
}

fn scored<'s>(topic: &Topic, file: &'s File, excerpt: &Excerpt, tests: bool) -> Vec<Part<'s>> {
    let mut parts = cut(&file.symbols, excerpt);
    let lines = topic.lines(&file.source.text);
    let mut often = vec![0.0; topic.words.len()];
    for part in &mut parts {
        let from = lines.partition_point(|(line, _)| *line < part.start);
        let inside = lines[from..]
            .iter()
            .take_while(|(line, _)| *line <= part.end);
        part.words = inside.map(|(_, word)| *word).collect();
        part.words.sort_unstable();
        part.words.dedup();
        part.words.iter().for_each(|word| often[*word] += 1.0);
    }
    let count = parts.len() as f64;
    let from = tests_from(&file.source);
    for part in &mut parts {
        let weight = |word: &usize| topic.words[*word].1 * (1.0 - COMMON * often[*word] / count);
        let inside: f64 = part.words.iter().map(weight).sum();
        let named = part.of.map_or(0.0, |n| topic.covers(n));
        let length = f64::from(part.end - part.start + 1).max(6.0);
        let test = !tests && from.is_some_and(|line| part.start >= line);
        part.score = (named + inside) / length.powf(LENGTH) * if test { TEST } else { 1.0 };
    }
    parts.retain(|part| part.score > 0.0);
    parts.sort_by(|a, b| b.score.total_cmp(&a.score));
    parts
}

/// How many files have a part for sure.
pub fn kept(room: usize) -> usize {
    (room / SHARE).clamp(1, KEPT)
}

/// Give `room` to the best parts of all files, which come best first. `each` are the things that
/// the question asks for, if there are several. The first files keep a
/// small part each. `lead` are lines of the first file that are shown in any case. That file is
/// then there for them and does not count as the best one.
pub fn divide<'s>(
    topic: &Topic,
    each: &[Topic],
    files: &'s [File],
    room: usize,
    tests: bool,
    lead: Option<(u32, u32)>,
) -> Vec<Chosen<'s>> {
    let mut out: Vec<Chosen> = Vec::new();
    let mut parts: Vec<(usize, Part)> = Vec::new();
    let mut left = room;
    let first = usize::from(lead.is_some());
    let most = files.get(first).or(files.first()).map_or(1.0, |f| f.score);
    for (i, file) in files.iter().enumerate() {
        let mut chosen = Chosen {
            excerpt: Excerpt::new(file.source.clone()),
            of: vec![],
            used: 0,
        };
        let mut own = combined(topic, each, file, &chosen.excerpt, tests);
        if i < first {
            if let Some((start, end)) = lead {
                chosen.used += chosen.excerpt.cost(start, end);
                chosen.excerpt.show(start, end);
            }
            left = left.saturating_sub(chosen.used + FILE + GAP * 2);
        } else if i < kept(room) + first {
            // Without a word of the question the file is there for another reason.
            left -= match own.first() {
                Some(best) => chosen.add(best, SMALL.min(left)),
                None => SMALL.min(left),
            };
        }
        out.push(chosen);
        let weight = (file.score / most).min(1.0) / (1.0 + LATER * i.saturating_sub(first) as f64);
        own.iter_mut().for_each(|part| part.score *= weight.powi(2));
        parts.extend(own.into_iter().map(|part| (i, part)));
    }
    parts.sort_by(|a, b| b.1.score.total_cmp(&a.1.score));
    for (i, part) in &parts {
        if left < LEAST {
            break;
        }
        left -= out[*i].add(part, left);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use freecg_overlay::catalog::Detail;

    fn function(name: &str, line: u32, end: u32) -> Symbol {
        Symbol {
            id: name.into(),
            kind: "function".into(),
            name: name.into(),
            file: "a.rs".into(),
            line,
            column: 0,
            detail: Detail {
                end_line: end,
                ..Detail::default()
            },
        }
    }

    #[test]
    fn a_short_answer_has_fewer_files() {
        assert_eq!([500, 9_000, 19_500, 90_000].map(kept), [1, 4, 10, 10]);
    }

    #[test]
    fn cuts_long_functions_into_windows() {
        let source = Source::new("x\n".repeat(110));
        let symbols = [
            function("short", 3, 42),
            function("inside", 5, 9),
            function("long", 45, 100),
        ];
        let excerpt = Excerpt::new(Rc::new(source));
        let parts: Vec<_> = (cut(&symbols, &excerpt).iter())
            .map(|p| (p.start, p.end, p.of.map_or("", |n| n.name.as_str())))
            .collect();
        let expected = [
            (1, 2, ""),
            (3, 42, "short"),
            (43, 44, ""),
            (45, 68, "long"),
            (57, 80, "long"),
            (69, 92, "long"),
            (81, 100, "long"),
            (101, 110, ""),
        ];
        assert_eq!(parts, expected);
    }
}
