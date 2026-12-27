// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! Rust items inside of a macro, such as `cfg_rt! { pub fn spawn() {} }`.
//!
//! The syntax tree has only tokens there. A macro that takes whole items nearly always emits
//! them as they are, so its name and its braces are replaced by spaces and the file is parsed
//! again. All places stay as they are. A macro with anything else inside is left alone.
use crate::trees::Fields;
use tree_sitter::{Node, Parser, Range, Tree};

/// Macros whose items are not code of this place.
const QUOTES: [&str; 5] = [
    "quote",
    "quote_spanned",
    "parse_quote",
    "parse_quote_spanned",
    "stringify",
];
/// Macros in macros.
const DEPTH: usize = 4;

/// The syntax tree of a Rust file with the items inside of macros.
pub(crate) fn parse(source: &str) -> Option<Tree> {
    let grammar = crate::walkers::grammar_for("rust")?;
    let tree = crate::trees::parse(&grammar, source)?;
    let mut finder = Finder {
        source,
        blank: Vec::new(),
    };
    finder.items(tree.root_node(), 0);
    if finder.blank.is_empty() {
        return Some(tree);
    }
    let mut text = source.as_bytes().to_vec();
    for (from, to) in finder.blank {
        for byte in &mut text[from..to] {
            if !matches!(byte, b'\n' | b'\r') {
                *byte = b' ';
            }
        }
    }
    let plain = String::from_utf8(text).ok()?;
    let better = crate::trees::parse(&grammar, &plain)?;
    let worse = better.root_node().has_error() && !tree.root_node().has_error();
    Some(if worse { tree } else { better })
}

struct Finder<'s> {
    source: &'s str,
    blank: Vec<(usize, usize)>,
}

impl Finder<'_> {
    /// Look at the macros between the items of a file, module, trait or `impl`.
    fn items(&mut self, list: Node<'_>, depth: usize) {
        let mut cursor = list.walk();
        for node in list.named_children(&mut cursor) {
            match node.kind() {
                "macro_invocation" => self.invocation(node, depth),
                "expression_statement" => {
                    if let Some(node) =
                        (node.named_child(0)).filter(|n| n.kind() == "macro_invocation")
                    {
                        self.invocation(node, depth);
                    }
                }
                "mod_item" | "impl_item" | "trait_item" => {
                    if let Some(body) = node.field("body") {
                        self.items(body, depth);
                    }
                }
                _ => {}
            }
        }
    }

    fn invocation(&mut self, node: Node<'_>, depth: usize) {
        let name = node.field("macro").map(|n| &self.source[n.byte_range()]);
        let name = name.and_then(|n| n.rsplit("::").next()).unwrap_or_default();
        let mut cursor = node.walk();
        let tokens = node
            .named_children(&mut cursor)
            .find(|n| n.kind() == "token_tree");
        let Some(tokens) = tokens.filter(|t| self.braces(*t)) else {
            return;
        };
        if depth >= DEPTH || QUOTES.contains(&name) {
            return;
        }
        // Each branch of `cfg_if! { if #[cfg(a)] { .. } else { .. } }` has items.
        let mut cursor = tokens.walk();
        let parts: Vec<Node> = match name {
            "cfg_if" => (tokens.named_children(&mut cursor))
                .filter(|n| n.kind() == "token_tree" && self.braces(*n))
                .collect(),
            _ => vec![tokens],
        };
        let known = self.blank.len();
        let mut from = node.start_byte();
        for part in parts {
            self.blank.push((from, part.start_byte() + 1));
            from = part.end_byte() - 1;
            let found = self.reread(part);
            let Some(tree) = found else {
                self.blank.truncate(known);
                return;
            };
            self.items(tree.root_node(), depth + 1);
        }
        if self.blank.len() > known {
            self.blank.push((from, node.end_byte()));
        }
    }

    fn braces(&self, tokens: Node<'_>) -> bool {
        self.source[tokens.byte_range()].starts_with('{')
    }

    /// Parse what is between two braces, if it is nothing but items.
    fn reread(&self, tokens: Node<'_>) -> Option<Tree> {
        let mut parser = Parser::new();
        parser
            .set_language(&crate::walkers::grammar_for("rust")?)
            .ok()?;
        let (open, close) = (
            tokens.child(0)?,
            tokens.child(tokens.child_count().checked_sub(1)?)?,
        );
        let range = Range {
            start_byte: open.end_byte(),
            end_byte: close.start_byte(),
            start_point: open.end_position(),
            end_point: close.start_position(),
        };
        parser.set_included_ranges(&[range]).ok()?;
        let tree = parser.parse(self.source, None)?;
        let root = tree.root_node();
        if root.has_error() {
            return None;
        }
        let mut cursor = root.walk();
        let mut some = false;
        for node in root.named_children(&mut cursor) {
            some |= match node.kind() {
                "function_item"
                | "function_signature_item"
                | "struct_item"
                | "enum_item"
                | "union_item"
                | "trait_item"
                | "impl_item"
                | "mod_item"
                | "const_item"
                | "static_item"
                | "type_item"
                | "use_declaration"
                | "foreign_mod_item"
                | "extern_crate_declaration"
                | "macro_definition"
                | "macro_invocation" => true,
                "expression_statement"
                    if node
                        .named_child(0)
                        .is_some_and(|n| n.kind() == "macro_invocation") =>
                {
                    true
                }
                "line_comment"
                | "block_comment"
                | "attribute_item"
                | "inner_attribute_item"
                | "empty_statement" => false,
                _ => return None,
            };
        }
        some.then(|| tree.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names of all functions and types, with their lines.
    fn names(source: &str) -> Vec<(String, usize)> {
        fn visit(node: Node<'_>, source: &str, out: &mut Vec<(String, usize)>) {
            if node.kind().ends_with("_item") {
                if let Some(name) = node.field("name") {
                    out.push((
                        source[name.byte_range()].into(),
                        name.start_position().row + 1,
                    ));
                }
            }
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                visit(child, source, out);
            }
        }
        let mut out = Vec::new();
        visit(parse(source).unwrap().root_node(), source, &mut out);
        out
    }

    #[test]
    fn items_inside_of_macros_are_found_at_their_place() {
        let source = "cfg_rt! {\n    use a::b;\n    /// Ü\n    pub fn spawn() { go! { fn no() {} } }\n    cfg_io! { struct Deep; }\n}\nimpl A {\n    cfg_net! {\n        fn send(&self) {}\n    }\n}\nfn last() {}\n";
        let expected = [("spawn", 4), ("Deep", 5), ("send", 9), ("last", 12)];
        assert_eq!(names(source), expected.map(|(n, l)| (n.to_owned(), l)));
        let source = "cfg_if::cfg_if! {\n    if #[cfg(unix)] {\n        fn one() {}\n    } else if #[cfg(windows)] {\n        fn two() {}\n    } else {\n        mod three;\n    }\n}\n";
        let expected = [("one", 3), ("two", 5), ("three", 7)];
        assert_eq!(names(source), expected.map(|(n, l)| (n.to_owned(), l)));
    }

    #[test]
    fn other_macros_are_left_alone() {
        for source in [
            "macro_rules! a { ($x:ident) => { fn $x() {} } }",
            "table! { users (id) { id -> Integer, } }",
            "bitflags! { struct Flags: u32 { const A = 1; } }",
            "quote! { fn made() {} }",
            "make!(fn round() {});",
            "names! { one, two }",
            "cfg_if! { if #[cfg(a)] { fn one() {} } else { 1 + 1 } }",
            "words! { }",
        ] {
            assert_eq!(names(source), [], "{source}");
        }
    }
}
