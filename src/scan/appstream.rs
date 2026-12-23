//! AppStream metadata: the long description, the licence and the developer, as Discover shows them.

use std::fs;
use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metainfo {
    pub summary: Option<String>,
    pub description: Option<String>,
    pub license: Option<String>,
    pub homepage: Option<String>,
    pub developer: Option<String>,
}

pub fn read(path: &Path, language: &str) -> Option<Metainfo> {
    parse(&fs::read_to_string(path).ok()?, language)
}

/// One paragraph or list item in the plain language or in the reader's one.
#[derive(Default)]
struct Text {
    plain: Vec<String>,
    local: Vec<String>,
}

impl Text {
    fn push(&mut self, local: bool, text: String) {
        if local {
            self.local.push(text);
        } else {
            self.plain.push(text);
        }
    }

    fn joined(self) -> Option<String> {
        let parts = if self.local.is_empty() {
            self.plain
        } else {
            self.local
        };
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Plain,
    Local,
    Foreign,
}

fn language_of(tag: &BytesStart<'_>, language: &str) -> Lang {
    let attribute = tag
        .attributes()
        .flatten()
        .find(|attribute| attribute.key.as_ref() == "xml:lang");
    match attribute {
        None => Lang::Plain,
        Some(attribute) if attribute.value.as_ref() == language => Lang::Local,
        Some(_) => Lang::Foreign,
    }
}

fn attribute_is(tag: &BytesStart<'_>, key: &str, value: &str) -> bool {
    tag.attributes()
        .flatten()
        .any(|attribute| attribute.key.as_ref() == key && attribute.value.as_ref() == value)
}

/// The element whose text is being collected.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Summary,
    Paragraph,
    ListEntry,
    License,
    Homepage,
    Developer,
}

impl Field {
    /// The field an element opens, from its name and where it sits: `path` holds the elements
    /// around it, the root first.
    fn of(tag: &BytesStart<'_>, name: &str, path: &[String]) -> Option<Field> {
        if path.len() == 1 {
            Self::top_level(tag, name)
        } else {
            Self::nested(name, path)
        }
    }

    fn top_level(tag: &BytesStart<'_>, name: &str) -> Option<Field> {
        match name {
            "summary" => Some(Field::Summary),
            "project_license" => Some(Field::License),
            "url" if attribute_is(tag, "type", "homepage") => Some(Field::Homepage),
            "developer_name" => Some(Field::Developer),
            _ => None,
        }
    }

    fn nested(name: &str, path: &[String]) -> Option<Field> {
        let in_description = || path.iter().any(|outer| outer == "description");
        match name {
            "p" if in_description() && path.len() <= 3 => Some(Field::Paragraph),
            "li" if in_description() => Some(Field::ListEntry),
            "name" if path.last().is_some_and(|parent| parent == "developer") => Some(Field::Developer),
            _ => None,
        }
    }
}

/// The field being collected: what it is, its language, and the element that closes it.
struct Open {
    field: Field,
    lang: Lang,
    tag: String,
}

/// What the reading has gathered so far.
#[derive(Default)]
struct Gathered {
    info: Metainfo,
    description: Text,
    summary: Text,
}

impl Gathered {
    /// Keeps the text of a closed field, unless it is empty or in another language.
    fn keep(&mut self, open: Open, text: String) {
        if open.lang == Lang::Foreign || text.is_empty() {
            return;
        }
        let local = open.lang == Lang::Local;
        match open.field {
            Field::Summary => self.summary.push(local, text),
            Field::Paragraph => self.description.push(local, text),
            Field::ListEntry => self.description.push(local, format!("- {text}")),
            Field::License => self.info.license = Some(text),
            Field::Homepage => self.info.homepage = Some(text),
            Field::Developer => {
                self.info.developer.get_or_insert(text);
            }
        }
    }

    fn finish(self) -> Metainfo {
        Metainfo {
            description: self.description.joined(),
            summary: self.summary.joined(),
            ..self.info
        }
    }
}

/// Where the reading is: the elements around it, the field being collected and its text.
struct Reading<'a> {
    language: &'a str,
    path: Vec<String>,
    open: Option<Open>,
    buffer: String,
    gathered: Gathered,
}

impl Reading<'_> {
    fn start(&mut self, tag: &BytesStart<'_>) {
        let name = tag.name().as_ref().to_owned();
        if self.open.is_none()
            && let Some(field) = Field::of(tag, &name, &self.path)
        {
            let lang = language_of(tag, self.language);
            self.open = Some(Open {
                field,
                lang,
                tag: name.clone(),
            });
            self.buffer.clear();
        }
        self.path.push(name);
    }

    fn text(&mut self, text: &str) {
        self.buffer.push_str(text);
    }

    fn end(&mut self, name: &str) {
        self.path.pop();
        if let Some(closed) = self.open.take_if(|open| open.tag == name) {
            let text = self.buffer.split_whitespace().collect::<Vec<_>>().join(" ");
            self.gathered.keep(closed, text);
        }
    }
}

pub fn parse(xml: &str, language: &str) -> Option<Metainfo> {
    let mut reader = Reader::from_str(xml);
    let mut reading = Reading {
        language,
        path: Vec::new(),
        open: None,
        buffer: String::new(),
        gathered: Gathered::default(),
    };
    loop {
        match reader.read_event().ok()? {
            Event::Start(tag) => reading.start(&tag),
            Event::Text(text) if reading.open.is_some() => reading.text(&text.into_inner()),
            Event::GeneralRef(entity) if reading.open.is_some() => {
                let name = entity.into_inner();
                reading.text(quick_xml::escape::resolve_xml_entity(&name).unwrap_or_default());
            }
            Event::End(tag) => reading.end(tag.name().as_ref()),
            Event::Eof => return Some(reading.gathered.finish()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0"?>
<component type="desktop">
  <id>app</id>
  <project_license>GPL-2.0-or-later</project_license>
  <developer id="org.kde"><name translate="no">KDE</name></developer>
  <summary>File Manager</summary>
  <summary xml:lang="de">Dateien</summary>
  <summary xml:lang="uk">Керування файлами</summary>
  <description>
    <p>Plain &amp; simple.</p>
    <p xml:lang="de">Einfach.</p>
    <p xml:lang="uk">Просто.</p>
    <ul><li xml:lang="uk">Швидко</li><li>Fast</li></ul>
  </description>
  <url type="bugtracker">https://bugs.example</url>
  <url type="homepage">https://example.org</url>
</component>"#;

    #[test]
    fn an_english_reader_gets_the_plain_text() {
        let info = parse(SAMPLE, "en").unwrap_or_default();
        assert_ne!(info.summary.as_deref(), Some("Керування файлами"));
        assert!(info.summary.is_some());
    }

    #[test]
    fn the_translation_is_taken_and_other_languages_dropped() {
        let info = parse(SAMPLE, "uk").unwrap_or_default();
        assert_eq!(info.summary.as_deref(), Some("Керування файлами"));
        assert_eq!(info.description.as_deref(), Some("Просто.\n\n- Швидко"));
    }

    #[test]
    fn the_facts_are_read() {
        let info = parse(SAMPLE, "uk").unwrap_or_default();
        assert_eq!(info.license.as_deref(), Some("GPL-2.0-or-later"));
        assert_eq!(info.developer.as_deref(), Some("KDE"));
        assert_eq!(info.homepage.as_deref(), Some("https://example.org"));
    }

    #[test]
    fn without_a_translation_the_plain_text_stays_and_entities_survive() {
        let xml = "<component><description><p>Plain &amp; simple</p></description></component>";
        let info = parse(xml, "uk").unwrap_or_default();
        assert_eq!(info.description.as_deref(), Some("Plain & simple"));
    }

    #[test]
    fn legacy_developer_name_is_read() {
        let xml = "<component><developer_name>GNOME</developer_name></component>";
        let info = parse(xml, "en").unwrap_or_default();
        assert_eq!(info.developer.as_deref(), Some("GNOME"));
    }
}
