use chumsky::{extra::ParserExtra, input::SliceInput, prelude::*, text::newline};
use regex::{Captures, Regex};
use std::{borrow::Cow, fmt::Display};

#[derive(Clone, Debug)]
struct Nodes<'a>(Vec<Node<'a>>);

impl<'a> std::ops::Deref for Nodes<'a> {
    type Target = Vec<Node<'a>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> std::ops::DerefMut for Nodes<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<'a> IntoIterator for Nodes<'a> {
    type IntoIter = std::vec::IntoIter<Node<'a>>;
    type Item = Node<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, 'b> IntoIterator for &'a Nodes<'b> {
    type IntoIter = std::slice::Iter<'a, Node<'b>>;
    type Item = &'a Node<'b>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a, 'b> IntoIterator for &'a mut Nodes<'b> {
    type IntoIter = std::slice::IterMut<'a, Node<'b>>;
    type Item = &'a mut Node<'b>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

impl<'a> FromIterator<Node<'a>> for Nodes<'a> {
    fn from_iter<T: IntoIterator<Item = Node<'a>>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[derive(Clone, Debug)]
enum Node<'a> {
    Text(&'a str),
    Wrap {
        kind: WrapKind<'a>,
        children: Nodes<'a>,
    },
    List {
        ordered: bool,
        items: Vec<Nodes<'a>>,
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
    fn inner_text(&self) -> Option<Cow<'_, str>> {
        match self {
            Self::Text(t) => Some(Cow::Borrowed(t)),
            Self::Wrap { children, .. } => {
                if children.len() == 1 {
                    children[0].inner_text()
                } else {
                    let mut out = None;
                    for child in children {
                        let child_text = child.inner_text()?;
                        let text = out.take().unwrap_or_default();
                        out = Some(format!("{text}{child_text}"));
                    }
                    out.map(Into::into)
                }
            }
            Self::List { .. } => None,
        }
    }
}

impl Display for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut depth = f.width().unwrap_or_default();
        match self {
            Self::Text(t) => f.write_str(t),
            Self::Wrap { kind, children } => match kind {
                WrapKind::H1 => write!(f, "# {children:depth$}"),
                WrapKind::H2 => write!(f, "## {children:depth$}"),
                WrapKind::H3 => write!(f, "### {children:depth$}"),
                WrapKind::Bold => write!(f, "**{children:depth$}**"),
                WrapKind::Underline => write!(f, "__{children:depth$}__"),
                WrapKind::Italic => write!(f, "_{children:depth$}_"),
                WrapKind::Strikethrough => write!(f, "~~{children:depth$}~~"),
                WrapKind::Spoiler => write!(f, "||{children:depth$}||"),
                WrapKind::Quote => write!(f, "> {}", children.to_string().replace("\n", "\n> ")),
                WrapKind::Code => write!(f, "```{children:depth$}```"),
                WrapKind::Link(url) => {
                    if children.len() == 1 && children[0].inner_text().as_deref() == Some(url) {
                        f.write_str(url)
                    } else {
                        write!(f, "[{children:depth$}]({url})")
                    }
                }
            },
            Self::List { ordered, items } => {
                for _ in 0..depth {
                    write!(f, "  ")?;
                }
                depth += 1;
                let prefix = if *ordered { "1." } else { "-" };
                for item in items {
                    writeln!(f, "{prefix} {item:depth$}")?;
                }
                Ok(())
            }
        }
    }
}

impl Display for Nodes<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let depth = f.width().unwrap_or_default();
        for node in self {
            write!(f, "{node:depth$}")?;
        }
        Ok(())
    }
}

pub fn format_steam(contents: impl AsRef<str>) -> String {
    // ironic that i went to all of this parsing trouble to avoid regex... just to still use regex
    //
    // whatever. less regex is still good
    let deadlock_sublist_re = Regex::new(r"(-+)-").unwrap();
    let md = parse_node()
        .repeated()
        .fold(String::default(), |mut s, n| {
            s.extend(n.as_ref().map(ToString::to_string));
            s
        })
        .parse(contents.as_ref())
        .unwrap();
    deadlock_sublist_re
        .replace_all(&md, |caps: &Captures| {
            let indent = caps[1].replace('-', "  ");
            format!("{indent}-")
        })
        .into_owned()
}

trait AnyExt<'src, I: Input<'src>, E: ParserExtra<'src, I>> {
    fn until<U>(
        self,
        terminator: impl Parser<'src, I, U, E> + Clone,
    ) -> impl Parser<'src, I, I::Slice, E> + Clone
    where
        I: SliceInput<'src>,
        Self: Sized + Clone;
}

impl<'src, I: Input<'src> + chumsky::input::ValueInput<'src>, E: ParserExtra<'src, I>>
    AnyExt<'src, I, E> for chumsky::primitive::Any<I, E>
{
    fn until<U>(
        self,
        terminator: impl Parser<'src, I, U, E> + Clone,
    ) -> impl Parser<'src, I, <I>::Slice, E> + Clone
    where
        I: SliceInput<'src>,
        Self: Sized + Clone,
    {
        self.and_is(terminator.clone().not())
            .repeated()
            .to_slice()
            .then_ignore(terminator)
    }
}

// Based on https://steamcommunity.com/comment/Recommendation/formattinghelp
fn parse_node<'a>() -> impl Parser<'a, &'a str, Option<Node<'a>>> {
    ignored().to(None).or(recursive(|parse_node| {
        let parse_nodes = parse_node.clone().repeated().collect();

        choice((
            newline().repeated().at_least(3).to(Node::Text("\n\n")),
            just("[p]").to(Node::Text("\n")),
            just("\\[").to(Node::Text("[")),
            just("[noparse]").ignore_then(any().until(just("[/noparse]")).map(Node::Text)),
            just("[list]")
                .to(false)
                .then(parse_list(parse_nodes.clone()).collect())
                .then_ignore(just("[/list]"))
                .or(just("[olist]")
                    .to(true)
                    .then(parse_list(parse_nodes.clone()).collect())
                    .then_ignore(just("[/olist]")))
                .map(|(ordered, items)| Node::List { ordered, items }),
            choice((
                just("[h1]")
                    .to(WrapKind::H1)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/h1]")),
                just("[h2]")
                    .to(WrapKind::H2)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/h2]")),
                just("[h3]")
                    .to(WrapKind::H3)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/h3]")),
                just("[b]")
                    .to(WrapKind::Bold)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/b]")),
                just("[u]")
                    .to(WrapKind::Underline)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/u]")),
                just("[i]")
                    .to(WrapKind::Italic)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/i]")),
                just("[strike]")
                    .to(WrapKind::Strikethrough)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/strike]")),
                just("[spoiler]")
                    .to(WrapKind::Spoiler)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/spoiler]")),
                just("[quote=")
                    .ignore_then(none_of(']').repeated())
                    .ignore_then(just(']'))
                    .to(WrapKind::Quote)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/quote]")),
                just("[code]")
                    .to(WrapKind::Code)
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/code]")),
                just("[url=\"")
                    .ignore_then(none_of('"').repeated().to_slice().map(WrapKind::Link))
                    .then_ignore(just("\"]"))
                    .then(parse_nodes.clone())
                    .then_ignore(just("[/url]")),
            ))
            .map(|(kind, children)| Node::Wrap { kind, children }),
            none_of('[')
                .repeated()
                .at_least(1)
                .to_slice()
                .map(Node::Text),
        ))
    })
    .map(Some))
}

fn ignored<'a>() -> impl Parser<'a, &'a str, ()> {
    choice((
        just("[/p]"),
        just("[hr]"),
        just("[/hr]"),
        just("[img").then_ignore(any().until(just("[/img]"))),
    ))
    .repeated()
    .at_least(1)
    .ignored()
}

fn parse_list<'a>(
    parse_node: impl Parser<'a, &'a str, Nodes<'a>> + Clone,
) -> impl IterParser<'a, &'a str, Nodes<'a>> + Clone {
    just("[*]").ignore_then(parse_node).repeated()
}
