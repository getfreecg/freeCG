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
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    rc::Rc,
};

/// How code is cut into parts.
#[derive(Clone, Copy)]
struct Size {
    /// A function of so many lines is one part.
    whole: u32,
    /// Lines of a part of longer code. The next one starts in its middle.
    window: u32,
}
const USUAL: Size = Size {
    whole: 40,
    window: 24,
};
/// For a short answer. In a long one so many pieces made Mistral open the files.
const SMALLER: Size = Size {
    whole: 24,
    window: 12,
};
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
/// Functions that the question names get at most this share of the room before the others.
const ASKED: f64 = 0.6;
/// The best parts fill this share of what is left before calls count.
const BEST: f64 = 0.6;
/// How much more a function then counts that the shown ones call.
const CALLED: f64 = 3.0;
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
fn cut<'s>(symbols: &'s [Symbol], excerpt: &Excerpt, size: Size) -> Vec<Part<'s>> {
    let last = excerpt.last();
    let mut functions: Vec<&Symbol> = (symbols.iter())
        .filter(|n| callable(&n.kind) && n.line > 0 && n.detail.end_line >= n.line)
        .collect();
    functions.sort_by_key(|n| (n.line, Reverse(n.detail.end_line)));
    let mut parts: Vec<Part> = Vec::new();
    let mut add = |mut start: u32, last: u32, of: Option<&'s Symbol>| {
        let short = last.saturating_sub(start) < size.whole;
        while start <= last {
            let end = if short {
                last
            } else {
                last.min(start + size.window - 1)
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
                start + size.window / 2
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
    /// The function to show first.
    pub meant: Option<String>,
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
    size: Size,
) -> Vec<Part<'s>> {
    let mut own = scored(topic, file, excerpt, tests, size);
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
        for p in scored(t, file, excerpt, tests, size) {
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

fn scored<'s>(
    topic: &Topic,
    file: &'s File,
    excerpt: &Excerpt,
    tests: bool,
    size: Size,
) -> Vec<Part<'s>> {
    let mut parts = cut(&file.symbols, excerpt, size);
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

/// What belongs to a question besides its words, for a short answer.
pub struct Near<'a> {
    /// The functions that it names.
    pub asked: &'a HashSet<String>,
    /// The functions that others call.
    pub calls: &'a dyn Fn(&[&Symbol]) -> HashSet<String>,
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
    near: Option<Near>,
) -> Vec<Chosen<'s>> {
    let size = if near.is_some() { SMALLER } else { USUAL };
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
        let mut own = combined(topic, each, file, &chosen.excerpt, tests, size);
        if let Some(id) = &file.meant {
            own.sort_by_key(|p| p.of.is_none_or(|n| n.id != *id));
        }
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
    let Some(near) = near else {
        fill(&mut out, parts, left);
        return out;
    };
    let id = |part: &Part<'s>| part.of.map(|n| n.id.as_str());
    // What the question names comes first, the shortest before the others.
    let mut asked: Vec<&(usize, Part)> = (parts.iter())
        .filter(|(_, p)| id(p).is_some_and(|id| near.asked.contains(id)))
        .collect();
    asked.sort_by_key(|(_, p)| {
        let of = p.of.map_or(0, |n| n.detail.end_line - n.line);
        (of, Reverse((p.score * 1e6) as u64))
    });
    let most = left - (left as f64 * ASKED) as usize;
    for (i, part) in asked {
        if left <= most || left < LEAST {
            break;
        }
        left -= out[*i].add(part, left - most);
    }
    parts.sort_by(|a, b| b.1.score.total_cmp(&a.1.score));
    let most = (left as f64 * (1.0 - BEST)) as usize;
    let mut rest = 0;
    for (n, (i, part)) in parts.iter().enumerate() {
        if left < LEAST || left <= most {
            break;
        }
        left -= out[*i].add(part, left);
        rest = n + 1;
    }
    // Then short functions that the shown code calls count more.
    let shown: Vec<&Symbol> = out.iter().flat_map(|c| c.of.iter().copied()).collect();
    let called = (near.calls)(&shown);
    let mut later: Vec<(usize, Part)> = parts.into_iter().skip(rest).collect();
    for (_, part) in &mut later {
        if id(part).is_some_and(|id| called.contains(id)) {
            part.score *= CALLED;
        }
    }
    fill(&mut out, later, left);
    out
}

/// Add the best parts while there is room.
fn fill<'s>(out: &mut [Chosen<'s>], mut parts: Vec<(usize, Part<'s>)>, mut left: usize) {
    parts.sort_by(|a, b| b.1.score.total_cmp(&a.1.score));
    for (i, part) in &parts {
        if left < LEAST {
            break;
        }
        left -= out[*i].add(part, left);
    }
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
        let source = Source::new("x\n".repeat(80));
        let symbols = [
            function("short", 3, 26),
            function("inside", 5, 9),
            function("long", 29, 70),
        ];
        let excerpt = Excerpt::new(Rc::new(source));
        let parts: Vec<_> = (cut(&symbols, &excerpt, SMALLER).iter())
            .map(|p| (p.start, p.end, p.of.map_or("", |n| n.name.as_str())))
            .collect();
        let expected = [
            (1, 2, ""),
            (3, 26, "short"),
            (27, 28, ""),
            (29, 40, "long"),
            (35, 46, "long"),
            (41, 52, "long"),
            (47, 58, "long"),
            (53, 64, "long"),
            (59, 70, "long"),
            (71, 80, ""),
        ];
        assert_eq!(parts, expected);
    }

    #[test]
    fn named_and_called_functions_come_before_others() {
        // Each function has one word of the question, and only some of them fit.
        let mut text = String::new();
        let mut symbols = Vec::new();
        for i in 0..40u32 {
            let line = i * 12 + 1;
            text += &format!("fn f{i}() {{\n");
            text += &"    send(parcel, parcel_van, parcel_depot);\n".repeat(10);
            text += "}\n";
            symbols.push(function(&format!("f{i}"), line, line + 11));
        }
        let files = [File {
            path: "a.rs".into(),
            symbols,
            source: Rc::new(Source::new(text)),
            score: 1.0,
            meant: None,
        }];
        let mut topic = Topic::default();
        topic.words = vec![("parcel".into(), 1.0)];
        let shown = |asked: &[&str], called: &[&str]| -> Vec<String> {
            let asked = asked.iter().map(|n| n.to_string()).collect();
            let near = Near {
                asked: &asked,
                calls: &|_| called.iter().map(|n| n.to_string()).collect(),
            };
            let chosen = divide(&topic, &[], &files, 5_000, false, None, Some(near));
            chosen[0].of.iter().map(|n| n.name.clone()).collect()
        };
        let has = |names: &[String], name: &str| names.iter().any(|n| n == name);
        let plain = shown(&[], &[]);
        assert!(!has(&plain, "f30") && !has(&plain, "f35"), "{plain:?}");
        let near = shown(&["f30"], &["f35"]);
        assert!(has(&near, "f30") && has(&near, "f35"), "{near:?}");
    }
}
