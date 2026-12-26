use std::{collections::HashMap, fs, sync::LazyLock};

const RULES_PATH: &str = "/usr/share/X11/xkb/rules/base.lst";
static LAYOUT_MAPPING_HOLY_BIBLE: LazyLock<HashMap<String, String>> =
    LazyLock::new(load_layout_names);

pub fn layout_name(code: &str) -> Option<&'static str> {
    LAYOUT_MAPPING_HOLY_BIBLE
        .get(code)
        .map(String::as_str)
}

fn load_layout_names() -> HashMap<String, String> {
    let Ok(contents) = fs::read_to_string(RULES_PATH) else {
        return HashMap::new();
    };

    let mut names = HashMap::new();
    let mut in_layout_section = false;

    for line in contents.lines() {
        if line.starts_with("!") {
            in_layout_section = line.trim() == "! layout";
            continue;
        }

        if in_layout_section {
            if let Some((code, name)) = line.trim().split_once(char::is_whitespace) {
                names.insert(code.to_string(), name.trim().to_string());
            }
        }
    }
    names
}
