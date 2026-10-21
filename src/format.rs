use aho_corasick::AhoCorasick;
use regex::{Captures, Regex};

const HEROES: &[&str] = &[
    "Abrams",
    "Apollo",
    "Bebop",
    "Billy",
    "Calico",
    "Celeste",
    "Doorman",
    "Drifter",
    "Dynamo",
    "Graves",
    "Grey Talon",
    "Haze",
    "Holliday",
    "Infernus",
    "Ivy",
    "Kelvin",
    "Lady Geist",
    "Lash",
    "McGinnis",
    "Mina",
    "Mirage",
    "Mo & Krill",
    "Paige",
    "Paradox",
    "Pocket",
    "Rat King",
    "Rem",
    "Seven",
    "Shiv",
    "Silver",
    "Sinclair",
    "Venator",
    "Victor",
    "Vindicta",
    "Viscous",
    "Vyper",
    "Warden",
    "Wraith",
    "Yamato",
];

// Based on https://steamcommunity.com/comment/Recommendation/formattinghelp
// TODO:
// - noparse
pub fn format_steam(contents: impl Into<String>) -> String {
    let mut contents = contents.into();

    let link_re = Regex::new(r"\[url=(.*?)\](.*)\[/url\]").unwrap();

    let image_re = Regex::new(r"\[img.*\[/img\]").unwrap();

    let quote_re = Regex::new(r"(?s)\[quote=.*?\](.*)\[/quote\]").unwrap();

    let list_re = Regex::new(r"(?s)\[list\](.*)\[/list\]").unwrap();

    let olist_re = Regex::new(r"(?s)\[olist\](.*)\[/olist\]").unwrap();

    contents = link_re
        .replace_all(&contents, |caps: &Captures| {
            let url = caps.get(1).unwrap().as_str();
            let text = caps.get(2).unwrap().as_str();
            if text == url {
                url.to_string()
            } else {
                format!("[{text}]({url})")
            }
        })
        .into_owned();
    contents = image_re.replace_all(&contents, "").into_owned();
    contents = quote_re
        .replace_all(&contents, |caps: &Captures| {
            let text = caps[1].replace("\n", "\n> ");
            format!("> {text}")
        })
        .into_owned();
    contents = list_re
        .replace_all(&contents, |caps: &Captures| caps[1].replace("[*]", "-"))
        .into_owned();
    contents = olist_re
        .replace_all(&contents, |caps: &Captures| caps[1].replace("[*]", "1."))
        .into_owned();

    contents = AhoCorasick::new([
        "[h1]",
        "[/h1]",
        "[h2]",
        "[/h2]",
        "[h3]",
        "[/h3]",
        "[b]",
        "[/b]",
        "[u]",
        "[/u]",
        "[i]",
        "[/i]",
        "[strike]",
        "[/strike]",
        "[spoiler]",
        "[/spoiler]",
        "[code]",
        "[/code]",
        "[hr]",
        "[/hr]",
    ])
    .unwrap()
    .replace_all(
        &contents,
        [
            "# ", "", "## ", "", "### ", "", "**", "**", "__", "__", "_", "_", "~~", "~~", "||",
            "||", "```", "```", "", "",
        ]
        .as_slice(),
    );

    format_inner(&contents)
}

// TODO: more advanced formatting
fn format_inner(md: &str) -> String {
    md.replace("\n\n\n", "\n\n")
}
