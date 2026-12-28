// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! Add freeCG to an agent that has no plugins.
use serde_json::{json, Value};
use std::{env, fs, io::ErrorKind, path::Path, path::PathBuf};

const BEGIN: &str = "<!-- freecg setup vibe -->";
const END: &str = "<!-- end of freecg setup vibe -->";
/// The call in the line. A line that somebody added by hand has it too.
const CALL: &str = "tools.mcp_freecg.freecg_explore(";
/// Vibe tells the model only the name of a server, so this has to be in its instructions.
/// Other agents can read the same file.
const LINE: &str = "For Mistral Vibe only: To find or read code, call freeCG before grep or opening files. Skip the tool search and call it with run_typescript: `async function main() { return await tools.mcp_freecg.freecg_explore({query: \"...\"}); }`. The query is a question or up to 24 names of symbols and files, all in one. Make one freeCG call per script, as Vibe cuts off longer results. Answer as soon as you can. Use text search for logs, data and anything that is not code.";

fn read(path: &Path) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("{}: {e}. Nothing was changed", path.display())),
    }
}

/// `text` with `block` as its last paragraph, in the line endings that it has.
fn append(text: &str, block: &str) -> String {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = text.to_owned();
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out += end;
        }
        out += end;
    }
    out + &block.replace('\n', end)
}

/// The settings with our server, or nothing if they have one of that name.
fn settings(text: &str, block: &str) -> Result<Option<String>, String> {
    let mut table = String::new();
    let mut kept = String::new();
    for line in text.split_inclusive('\n') {
        let code: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        let code = code.split('#').next().unwrap_or_default();
        if code.starts_with('[') {
            table = code.into();
        }
        if table == "[[mcp_servers]]" && matches!(code, "name=\"freecg\"" | "name='freecg'") {
            return Ok(None);
        }
        if table.is_empty() && code.starts_with("mcp_servers=") {
            // An empty list and a table of that name do not go together.
            if code == "mcp_servers=[]" {
                continue;
            }
            return Err(format!(
                "the settings of Vibe list `mcp_servers` in one value. Nothing was changed. \
                 Add freeCG to it yourself:\n{block}"
            ));
        }
        kept += line;
    }
    Ok(Some(append(&kept, block)))
}

/// The instructions with our line, or nothing if they are up to date.
fn instructions(text: &str) -> Result<Option<String>, String> {
    let Some(begin) = text.find(BEGIN) else {
        let block = format!("{BEGIN}\n{LINE}\n{END}\n");
        return Ok((!text.contains(CALL)).then(|| append(text, &block)));
    };
    let from = begin + BEGIN.len();
    let to = text[from..]
        .find(END)
        .ok_or("the instructions of Vibe lack the freeCG end line. Nothing was changed")?;
    let old = &text[from..from + to];
    if old.trim() == LINE {
        return Ok(None);
    }
    let end = if old.contains("\r\n") { "\r\n" } else { "\n" };
    let rest = &text[from + to..];
    Ok(Some(format!("{}{end}{LINE}{end}{rest}", &text[..from])))
}

pub fn vibe(cache: Option<PathBuf>) -> Result<Value, String> {
    let home = env::var_os("VIBE_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".vibe")))
        .ok_or("no home directory")?;
    if !home.is_dir() {
        return Err(format!(
            "Mistral Vibe has no folder {}. Start it once, or set VIBE_HOME",
            home.display()
        ));
    }
    let program = env::current_exe().map_err(|e| e.to_string())?;
    let mut args = vec!["mcp".to_owned()];
    if let Some(cache) = crate::cache::chosen(cache)? {
        let cache = crate::own(Some(cache))?;
        let cache = cache.to_str().ok_or("a path is not UTF-8")?;
        args.extend(["--cache".into(), cache.into()]);
    }
    let program = program.to_str().ok_or("a path is not UTF-8")?;
    // A JSON string is a TOML string too.
    let block = format!(
        "[[mcp_servers]]\nname = \"freecg\"\ntransport = \"stdio\"\ncommand = {}\nargs = {}\nstartup_timeout_sec = 30\ntool_timeout_sec = 300\n",
        json!(program),
        json!(args)
    );
    let (config, guide) = (home.join("config.toml"), home.join("AGENTS.md"));
    let new = [
        (&config, settings(&read(&config)?, &block)?),
        (&guide, instructions(&read(&guide)?)?),
    ];
    let mut files = serde_json::Map::new();
    for (path, text) in new {
        let state = if text.is_some() {
            "changed"
        } else {
            "unchanged"
        };
        if let Some(text) = text {
            // Not renamed into place, as the file can be a link to a shared one.
            fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        files.insert(path.display().to_string(), state.into());
    }
    Ok(json!({"files": files, "note": "Restart Vibe to use it."}))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: &str = "[[mcp_servers]]\nname = \"freecg\"\n";

    #[test]
    fn a_server_is_added_once_and_others_stay() {
        assert_eq!(settings("", BLOCK).unwrap().unwrap(), BLOCK);
        let old = "model = \"x\"\r\nmcp_servers = [] # none\r\n\r\n[tools]\r\nname = \"freecg\"";
        let new = settings(old, BLOCK).unwrap().unwrap();
        assert_eq!(
            new,
            "model = \"x\"\r\n\r\n[tools]\r\nname = \"freecg\"\r\n\r\n[[mcp_servers]]\r\nname = \"freecg\"\r\n"
        );
        assert_eq!(settings(&new, BLOCK).unwrap(), None);
        assert_eq!(
            settings("[[ mcp_servers ]]\nname = 'freecg'", BLOCK).unwrap(),
            None
        );
        assert!(settings("mcp_servers = [{name = \"a\"}]\n", BLOCK).is_err());
    }

    #[test]
    fn the_line_is_added_once_and_an_old_one_is_replaced() {
        let new = instructions("# Mine").unwrap().unwrap();
        assert_eq!(new, format!("# Mine\n\n{BEGIN}\n{LINE}\n{END}\n"));
        assert_eq!(instructions(&new).unwrap(), None);
        let old = format!("a\r\n{BEGIN}\r\nold\r\n{END}\r\nb\r\n");
        let new = instructions(&old).unwrap().unwrap();
        assert_eq!(new, old.replace("old", LINE));
        // Somebody's own line stays as it is.
        assert_eq!(instructions(&format!("Use {CALL}x)")).unwrap(), None);
        assert!(instructions(BEGIN).is_err());
    }
}
