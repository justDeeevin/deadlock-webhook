use chumsky::{prelude::*, text::newline};

#[derive(Clone, Debug)]
enum Node<'a> {
    Text(&'a str),
    DoubleNewline,
    Wrap {
        kind: WrapKind<'a>,
        child: Box<Self>,
    },
    List {
        ordered: bool,
        items: Vec<Self>,
    },
}

#[derive(Clone, Copy, Debug)]
enum WrapKind<'a> {
    H1,
    H2,
    H3,
    Bold,
    Underline,
    Italic,
    Strikethrough,
    Spoiler,
    Quote,
    Code,
    Link(&'a str),
}

impl Node<'_> {
    fn inner_text(&self) -> Option<&str> {
        match self {
            Self::Text(t) => Some(t),
            Self::DoubleNewline => Some("\n\n"),
            Self::Wrap { child, .. } => child.inner_text(),
            Self::List { .. } => None,
        }
    }
}

impl std::fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(t) => f.write_str(t),
            Self::DoubleNewline => f.write_str("\n\n"),
            Self::Wrap { kind, child } => match kind {
                WrapKind::H1 => write!(f, "# {child}"),
                WrapKind::H2 => write!(f, "## {child}"),
                WrapKind::H3 => write!(f, "### {child}"),
                WrapKind::Bold => write!(f, "**{child}**"),
                WrapKind::Underline => write!(f, "__{child}__"),
                WrapKind::Italic => write!(f, "_{child}_"),
                WrapKind::Strikethrough => write!(f, "~~{child}~~"),
                WrapKind::Spoiler => write!(f, "||{child}||"),
                WrapKind::Quote => write!(f, "> {}", child.to_string().replace("\n", "\n> ")),
                WrapKind::Code => write!(f, "```{child}```"),
                WrapKind::Link(url) => {
                    if child.inner_text() == Some(url) {
                        f.write_str(url)
                    } else {
                        write!(f, "[{child}]({url})")
                    }
                }
            },
            Self::List { ordered, items } => {
                let prefix = if *ordered { "-" } else { "1." };
                for item in items {
                    writeln!(f, "{prefix} {item}")?;
                }
                Ok(())
            }
        }
    }
}

pub fn format_steam(contents: impl AsRef<str>) -> String {
    parse_node()
        .repeated()
        .fold(String::default(), |s, n| {
            if let Some(n) = n {
                format!("{s}{n}")
            } else {
                s
            }
        })
        .parse(dbg!(contents.as_ref()))
        .unwrap()
}

// Based on https://steamcommunity.com/comment/Recommendation/formattinghelp
fn parse_node<'a>() -> impl Parser<'a, &'a str, Option<Node<'a>>> {
    ignored().to(None).or(recursive(|parse_node| {
        let boxed = parse_node.clone().map(Box::new);
        choice((
            just("[noparse]").ignore_then(
                any()
                    .and_is(just("[/noparse]").not())
                    .repeated()
                    .to_slice()
                    .map(Node::Text),
            ),
            just("[list]")
                .to(false)
                .then(parse_list(parse_node.clone()).collect())
                .then_ignore(just("[/list]"))
                .or(just("[olist]")
                    .to(true)
                    .then(parse_list(parse_node.clone()).collect())
                    .then_ignore(just("[/olist]")))
                .map(|(ordered, items)| Node::List { ordered, items }),
            newline().repeated().at_least(3).to(Node::DoubleNewline),
            choice((
                just("[h1]")
                    .to(WrapKind::H1)
                    .then(boxed.clone())
                    .then_ignore(just("[/h1]")),
                just("[h2]")
                    .to(WrapKind::H2)
                    .then(boxed.clone())
                    .then_ignore(just("[/h2]")),
                just("[h3]")
                    .to(WrapKind::H3)
                    .then(boxed.clone())
                    .then_ignore(just("[/h3]")),
                just("[b]")
                    .to(WrapKind::Bold)
                    .then(boxed.clone())
                    .then_ignore(just("[/b]")),
                just("[u]")
                    .to(WrapKind::Underline)
                    .then(boxed.clone())
                    .then_ignore(just("[/u]")),
                just("[i]")
                    .to(WrapKind::Italic)
                    .then(boxed.clone())
                    .then_ignore(just("[/i]")),
                just("[strike]")
                    .to(WrapKind::Strikethrough)
                    .then(boxed.clone())
                    .then_ignore(just("[/strike]")),
                just("[spoiler]")
                    .to(WrapKind::Spoiler)
                    .then(boxed.clone())
                    .then_ignore(just("[/spoiler]")),
                just("[quote=")
                    .ignore_then(none_of(']').repeated())
                    .ignore_then(just(']'))
                    .to(WrapKind::Quote)
                    .then(boxed.clone())
                    .then_ignore(just("[/quote]")),
                just("[code]")
                    .to(WrapKind::Code)
                    .then(boxed.clone())
                    .then_ignore(just("[/code]")),
                just("[url=")
                    .ignore_then(none_of(']').repeated().to_slice().map(WrapKind::Link))
                    .then_ignore(just(']'))
                    .then(boxed.clone())
                    .then_ignore(just("[/url]")),
            ))
            .map(|(kind, child)| Node::Wrap { kind, child }),
            none_of('[').repeated().to_slice().map(Node::Text),
        ))
    })
    .map(Some))
}

fn ignored<'a>() -> impl Parser<'a, &'a str, ()> {
    todo()
}

fn parse_list<'a>(
    parse_node: impl Parser<'a, &'a str, Node<'a>> + Clone,
) -> impl IterParser<'a, &'a str, Node<'a>> + Clone {
    just("[*]").ignore_then(parse_node).repeated()
}
