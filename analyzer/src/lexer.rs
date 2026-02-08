use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r" \r\n\t")]
pub enum Token {
    #[regex("[0-9]+", |lex| lex.slice().parse().ok())]
    Integer(u64),

    #[regex("[a-zA-Z]+", priority=1, callback = |s| s.slice().to_owned())]
    Text(String),

    // SPECIAL CHARACTERS
    #[token("/")]
    Slash,
    #[token("\\")]
    BackSlach,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("[")]
    LSquareBracket,
    #[token("]")]
    RSquareBracket,
    #[token(">")]
    RAngleBracket,
    #[token("<")]
    LAngleBracket,
    #[token("=")]
    Eq,
    #[token(".")]
    Point,
    #[token(":")]
    Colon,
    #[token(";")]
    SemiColon,
    #[token(",")]
    Comma,
    // Arithmetic operations
    #[token("+")]
    Add,
    #[token("-")]
    Sub,

    // HTML tag by alphabetic order
    #[token("abbreviation")]
    Abbreviation,
    #[token("acronym")]
    Acronym,
    #[token("address")]
    Address,
    #[token("anchor")]
    Anchor,
    #[token("applet")]
    Applet,
    #[token("area")]
    Area,
    #[token("article")]
    Article,
    #[token("aside")]
    Aside,
    #[token("audio")]
    Audio,
    #[token("base")]
    Base,
    #[token("basefont")]
    Basefont,
    #[token("bdi")]
    Bdi,
    #[token("bdo")]
    Bdo,
    #[token("bgsound")]
    Bgsound,
    #[token("big")]
    Big,
    #[token("blockquote")]
    Blockquote,
    #[token("body")]
    Body,
    #[token("bold")]
    Bold,
    #[token("break")]
    Brk,
    #[token("button")]
    Button,
    #[token("caption")]
    Caption,
    #[token("canvas")]
    Canvas,
    #[token("center")]
    Center,
    #[token("cite")]
    Cite,
    #[token("code")]
    Code,
    #[token("colgroup")]
    Colgroup,
    #[token("column")]
    Column,
    #[token("comment")]
    Comment,
    #[token("data")]
    Data,
    #[token("datalist")]
    Datalist,
    #[token("dd")]
    Dd,
    #[token("define")]
    Define,
    #[token("delete")]
    Delete,
    #[token("details")]
    Details,
    #[token("dialog")]
    Dialog,
    #[token("dir")]
    Dir,
    #[token("div")]
    Div,
    #[token("dl")]
    Dl,
    #[token("dt")]
    Dt,
    #[token("embed")]
    Embed,
    #[token("fieldset")]
    Fieldset,
    #[token("figcaption")]
    Figcaption,
    #[token("figure")]
    Figure,
    #[token("font")]
    Font,
    #[token("footer")]
    Footer,
    #[token("form")]
    Form,
    #[token("frame")]
    Frame,
    #[token("frameset")]
    Frameset,
    #[token("head")]
    Head,
    #[token("header")]
    Header,
    #[token("heading")]
    Heading,
    #[token("hgroup")]
    Hgroup,
    #[token("hr")]
    Hr,
    #[token("html")]
    Html,
    #[token("iframes")]
    Iframes,
    #[token("image")]
    Image,
    #[token("input")]
    Input,
    #[token("ins")]
    Ins,
    #[token("isindex")]
    Isindex,
    #[token("italic")]
    Italic,
    #[token("kbd")]
    Kbd,
    #[token("keygen")]
    Keygen,
    #[token("label")]
    Label,
    #[token("legend")]
    Legend,
    #[token("link")]
    Link,
    #[token("list")]
    List,
    #[token("main")]
    Main,
    #[token("mark")]
    Mark,
    #[token("marquee")]
    Marquee,
    #[token("menuitem")]
    Menuitem,
    #[token("meta")]
    Meta,
    #[token("meter")]
    Meter,
    #[token("nav")]
    Nav,
    #[token("nobreak")]
    Nobreak,
    #[token("noembed")]
    Noembed,
    #[token("noscript")]
    Noscript,
    #[token("object")]
    Object,
    #[token("optgroup")]
    Optgroup,
    #[token("option")]
    Option,
    #[token("output")]
    Output,
    #[token("paragraphs")]
    Paragraphs,
    #[token("param")]
    Param,
    #[token("phrase")]
    Phrase,
    #[token("pre")]
    Pre,
    #[token("progress")]
    Progress,
    #[token("q")]
    Q,
    #[token("rp")]
    Rp,
    #[token("rt")]
    Rt,
    #[token("ruby")]
    Ruby,
    #[token("s")]
    S,
    #[token("samp")]
    Samp,
    #[token("script")]
    Script,
    #[token("section")]
    Section,
    #[token("small")]
    Small,
    #[token("source")]
    Source,
    #[token("spacer")]
    Spacer,
    #[token("span")]
    Span,
    #[token("strike")]
    Strike,
    #[token("strong")]
    Strong,
    #[token("style")]
    Style,
    #[token("sub	")]
    TagSub,
    #[token("sup")]
    Sup,
    #[token("summary")]
    Summary,
    #[token("svg")]
    Svg,
    #[token("table")]
    Table,
    #[token("tbody")]
    Tbody,
    #[token("td")]
    Td,
    #[token("template")]
    Template,
    #[token("tfoot")]
    Tfoot,
    #[token("th")]
    Th,
    #[token("thead")]
    Thead,
    #[token("time")]
    Time,
    #[token("title")]
    Title,
    #[token("tr")]
    Tr,
    #[token("track")]
    Track,
    #[token("tt")]
    Tt,
    #[token("underline")]
    Underline,
    #[token("var")]
    Var,
    #[token("video")]
    Video,
    #[token("wbr")]
    Wbr,
    #[token("xmp")]
    Xmp,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Integer(i) => write!(f, "{i}"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LSquareBracket => write!(f, "["),
            Token::RSquareBracket => write!(f, "]"),
            Token::RAngleBracket => write!(f, ">"),
            Token::LAngleBracket => write!(f, "<"),
            Token::Eq => write!(f, "="),
            Token::Point => write!(f, "."),
            Token::Colon => write!(f, ":"),
            Token::SemiColon => write!(f, ";"),
            Token::Div => write!(f, "div"),
            Token::Frame => write!(f, "frame"),
            Token::Head => write!(f, "head"),
            Token::Html => write!(f, "html"),
            Token::Iframes => write!(f, "iframe"),
            Token::Image => write!(f, "image"),
            Token::Input => write!(f, "input"),
            Token::Span => write!(f, "span"),
            Token::Strong => write!(f, "strong"),
            Token::Style => write!(f, "style"),
            Token::Sub => write!(f, "-"),
            Token::Tr => write!(f, "tr"),
            Token::Video => write!(f, "video"),
            Token::Comma => write!(f, ","),
            Token::Add => write!(f, "+"),
            Token::TagSub => write!(f, "sub"),
            Token::Text(s) => write!(f, "{s}"),
            Token::Abbreviation => write!(f, "abbreviation"),
            Token::Acronym => write!(f, "acronym"),
            Token::Address => write!(f, "addr"),
            Token::Anchor => write!(f, "anchor"),
            Token::Applet => write!(f, "applet"),
            Token::Area => write!(f, "area"),
            Token::Article => write!(f, "article"),
            Token::Aside => write!(f, "aside"),
            Token::Audio => write!(f, "audio"),
            Token::Base => write!(f, "base"),
            Token::Basefont => todo!(),
            Token::Bdi => todo!(),
            Token::Bdo => todo!(),
            Token::Bgsound => todo!(),
            Token::Big => todo!(),
            Token::Blockquote => todo!(),
            Token::Body => write!(f, "body"),
            Token::Bold => todo!(),
            Token::Brk => write!(f, "brk"),
            Token::Button => todo!(),
            Token::Caption => todo!(),
            Token::Canvas => write!(f, "canvas"),
            Token::Center => write!(f, "center"),
            Token::Cite => todo!(),
            Token::Code => write!(f, "code"),
            Token::Colgroup => todo!(),
            Token::Column => write!(f, "column"),
            Token::Comment => todo!(),
            Token::Data => todo!(),
            Token::Datalist => todo!(),
            Token::Dd => todo!(),
            Token::Define => todo!(),
            Token::Delete => todo!(),
            Token::Details => write!(f, "details"),
            Token::Dialog => todo!(),
            Token::Dir => todo!(),
            Token::Dl => todo!(),
            Token::Dt => todo!(),
            Token::Embed => todo!(),
            Token::Fieldset => todo!(),
            Token::Figcaption => todo!(),
            Token::Figure => todo!(),
            Token::Font => write!(f, "font"),
            Token::Footer => write!(f, "footer"),
            Token::Form => todo!(),
            Token::Frameset => todo!(),
            Token::Header => write!(f, "header"),
            Token::Heading => write!(f, "heading"),
            Token::Hgroup => todo!(),
            Token::Hr => todo!(),
            Token::Ins => todo!(),
            Token::Isindex => todo!(),
            Token::Italic => todo!(),
            Token::Kbd => todo!(),
            Token::Keygen => todo!(),
            Token::Label => todo!(),
            Token::Legend => todo!(),
            Token::Link => write!(f, "link"),
            Token::List => write!(f, "list"),
            Token::Main => write!(f, "main"),
            Token::Mark => todo!(),
            Token::Marquee => todo!(),
            Token::Menuitem => todo!(),
            Token::Meta => write!(f, "meta"),
            Token::Meter => write!(f, "meter"),
            Token::Nav => todo!(),
            Token::Nobreak => todo!(),
            Token::Noembed => todo!(),
            Token::Noscript => todo!(),
            Token::Object => todo!(),
            Token::Optgroup => todo!(),
            Token::Option => todo!(),
            Token::Output => todo!(),
            Token::Paragraphs => todo!(),
            Token::Param => todo!(),
            Token::Phrase => todo!(),
            Token::Pre => todo!(),
            Token::Progress => todo!(),
            Token::Q => todo!(),
            Token::Rp => todo!(),
            Token::Rt => todo!(),
            Token::Ruby => todo!(),
            Token::S => todo!(),
            Token::Samp => todo!(),
            Token::Script => todo!(),
            Token::Section => write!(f, "section"),
            Token::Small => write!(f, "small"),
            Token::Source => todo!(),
            Token::Spacer => todo!(),
            Token::Strike => todo!(),
            Token::Sup => todo!(),
            Token::Summary => todo!(),
            Token::Svg => write!(f, "svg"),
            Token::Table => write!(f, "table"),
            Token::Tbody => todo!(),
            Token::Td => todo!(),
            Token::Template => todo!(),
            Token::Tfoot => todo!(),
            Token::Th => todo!(),
            Token::Thead => todo!(),
            Token::Time => todo!(),
            Token::Title => write!(f, "title"),
            Token::Track => todo!(),
            Token::Tt => todo!(),
            Token::Underline => todo!(),
            Token::Var => todo!(),
            Token::Wbr => todo!(),
            Token::Xmp => todo!(),
            Token::Slash => write!(f, "/"),
            Token::BackSlach => write!(f, "\\"),
        }
    }
}
