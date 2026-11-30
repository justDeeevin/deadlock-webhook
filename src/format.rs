use aho_corasick::AhoCorasick;
use regex::{Captures, Regex};
use std::borrow::Cow;

// Based on https://steamcommunity.com/comment/Recommendation/formattinghelp
// TODO:
// - noparse
pub fn format_steam(contents: impl Into<String>) -> String {
    let contents = contents.into();
    let out = Cow::Borrowed(contents.as_str());

    let link_re = Regex::new(r"\[url=(.*?)\](.*)\[/url\]").unwrap();

    let image_re = Regex::new(r"\[img.*\[/img\]").unwrap();

    let quote_re = Regex::new(r"(?s)\[quote=.*?\](.*)\[/quote\]").unwrap();

    let list_re = Regex::new(r"(?s)\[list\](.*)\[/list\]").unwrap();

    let olist_re = Regex::new(r"(?s)\[olist\](.*)\[/olist\]").unwrap();

    let subitem_re = Regex::new(r"(-+)-").unwrap();

    let out = link_re.replace_all(&out, |caps: &Captures| {
        let url = caps.get(1).unwrap().as_str();
        let text = caps.get(2).unwrap().as_str();
        if text == url {
            url.to_string()
        } else {
            format!("[{text}]({url})")
        }
    });
    let out = image_re.replace_all(&out, "");
    let out = quote_re.replace_all(&out, |caps: &Captures| {
        let text = caps[1].replace("\n", "\n> ");
        format!("> {text}")
    });
    let out = subitem_re.replace_all(&out, |caps: &Captures| {
        format!("{}-", caps[1].replace('-', "  "))
    });
    let out = list_re.replace_all(&out, |caps: &Captures| caps[1].replace("[*]", "-"));
    let out = olist_re.replace_all(&out, |caps: &Captures| caps[1].replace("[*]", "1."));

    let out = AhoCorasick::new([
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
        "[p]",
        "[/p]",
    ])
    .unwrap()
    .replace_all(
        &out,
        [
            "# ", "", "## ", "", "### ", "", "**", "**", "__", "__", "_", "_", "~~", "~~", "||",
            "||", "```", "```", "", "", "\n", "",
        ]
        .as_slice(),
    );

    format_inner(&out)
}

// TODO: more advanced formatting
fn format_inner(md: &str) -> String {
    md.replace("\n\n\n", "\n\n")
}
