//! A book's metadata, as ComicInfo.xml carries it in a CBZ: the Anansi
//! Project's ComicInfo v2.1 draft, which Kavita and Komga read, plus Kavita's
//! `LocalizedSeries` and `SeriesSort`. Fork addition.
//!
//! The fields keep ComicInfo's element names, so the project file, the agent,
//! and the XML say the same. `PageCount` and `Pages` aren't kept: export makes
//! them from the pages it writes, so they can't disagree with them.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::{Map, Value};
use specta::Type;

/// The elements ComicInfo.xml derives from the pages, which reading skips.
const DERIVED: [&str; 2] = ["PageCount", "Pages"];

/// One book's ComicInfo. Lists, such as `Genre` or `Characters`, are
/// comma-separated, as in the XML.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ComicInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    /// The book's number in its series, which needn't be whole, such as 12.5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// How many books the series has; Kavita takes one above 0 as the series
    /// having ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternate_series: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternate_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternate_count: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub writer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub penciller: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colorist: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letterer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_artist: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translator: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// Pages about the book, separated by spaces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<String>,
    /// The language of the book's text, as an ISO code, such as `ja`.
    #[serde(
        default,
        rename = "LanguageISO",
        skip_serializing_if = "Option::is_none"
    )]
    pub language_iso: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub black_and_white: Option<YesNo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manga: Option<Manga>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub characters: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teams: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locations: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_information: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_arc: Option<String>,
    /// The book's place in each of `story_arc`'s arcs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_arc_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_rating: Option<AgeRating>,
    /// From 0 to 5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_rating: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_character_or_team: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<String>,
    /// An ISBN, EAN, or another GTIN of the book.
    #[serde(default, rename = "GTIN", skip_serializing_if = "Option::is_none")]
    pub gtin: Option<String>,
    /// Kavita's: the series' name in another language, which it groups and
    /// searches under as `series`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub localized_series: Option<String>,
    /// Kavita's: the name the series sorts by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_sort: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
pub enum YesNo {
    Unknown,
    No,
    Yes,
}

/// Whether the book is manga, and read right to left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
pub enum Manga {
    Unknown,
    No,
    Yes,
    YesAndRightToLeft,
}

/// ComicInfo's ratings, from its schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
pub enum AgeRating {
    Unknown,
    #[serde(rename = "Adults Only 18+")]
    AdultsOnly18,
    #[serde(rename = "Early Childhood")]
    EarlyChildhood,
    Everyone,
    #[serde(rename = "Everyone 10+")]
    Everyone10,
    G,
    #[serde(rename = "Kids to Adults")]
    KidsToAdults,
    M,
    #[serde(rename = "MA15+")]
    Ma15,
    #[serde(rename = "Mature 17+")]
    Mature17,
    #[serde(rename = "PG")]
    Pg,
    #[serde(rename = "R18+")]
    R18,
    #[serde(rename = "Rating Pending")]
    RatingPending,
    Teen,
    #[serde(rename = "X18+")]
    X18,
}

/// A ComicInfo.xml read: its metadata, and the elements it had that
/// ComicInfo doesn't, which were left out.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub info: ComicInfo,
    pub dropped: Vec<String>,
}

/// One exported page, as `<Pages>` lists it.
#[derive(Clone, Copy, Debug)]
pub struct PageInfo {
    pub width: u32,
    pub height: u32,
}

impl ComicInfo {
    /// Reads a ComicInfo.xml. An element with nothing in it, or ComicInfo's
    /// own -1 for an unset number, is unset; one ComicInfo lacks is left out
    /// and named. A value of the wrong kind fails the whole read.
    pub fn from_xml(xml: &str) -> Result<Read, String> {
        let elements: BTreeMap<String, Element> =
            quick_xml::de::from_str(xml).map_err(|error| format!("not ComicInfo XML: {error}"))?;
        let schema = serde_json::to_value(schemars::schema_for!(ComicInfo)).expect("a schema");
        let properties = &schema["properties"];
        let (mut fields, mut dropped) = (Map::new(), Vec::new());
        for (name, Element(text)) in elements {
            // A root's attributes, such as its namespaces, come as `@name`.
            if name.starts_with('@') || DERIVED.contains(&name.as_str()) {
                continue;
            }
            let Some(property) = properties.get(&name) else {
                dropped.push(name);
                continue;
            };
            let Some(text) = text
                .map(|text| text.trim().to_owned())
                .filter(|t| !t.is_empty())
            else {
                continue;
            };
            let kind = |kind: &str| {
                let types = &property["type"];
                *types == kind
                    || types
                        .as_array()
                        .is_some_and(|all| all.contains(&kind.into()))
            };
            let value = if kind("integer") {
                let number: i64 = text
                    .parse()
                    .map_err(|_| format!("{name}: \"{text}\" isn't a whole number"))?;
                if number < 0 {
                    continue;
                }
                Value::from(number)
            } else if kind("number") {
                let number: f64 = text
                    .parse()
                    .map_err(|_| format!("{name}: \"{text}\" isn't a number"))?;
                Value::from(number)
            } else {
                Value::String(text)
            };
            fields.insert(name, value);
        }
        let info =
            serde_json::from_value(Value::Object(fields)).map_err(|error| error.to_string())?;
        Ok(Read { info, dropped })
    }

    /// The ComicInfo.xml of a book of `pages`, the first its cover.
    #[must_use]
    pub fn to_xml(&self, pages: &[PageInfo]) -> String {
        #[derive(Serialize)]
        struct Pages {
            #[serde(rename = "Page")]
            page: Vec<Page>,
        }
        #[derive(Serialize)]
        struct Page {
            #[serde(rename = "@Image")]
            image: usize,
            #[serde(rename = "@Type", skip_serializing_if = "Option::is_none")]
            kind: Option<&'static str>,
            #[serde(rename = "@ImageWidth")]
            width: u32,
            #[serde(rename = "@ImageHeight")]
            height: u32,
        }
        let fields = quick_xml::se::to_string(self).expect("ComicInfo serializes");
        let inside = fields
            .strip_prefix("<ComicInfo>")
            .and_then(|rest| rest.strip_suffix("</ComicInfo>"))
            .unwrap_or_default();
        let count = pages.len();
        let pages = Pages {
            page: pages
                .iter()
                .enumerate()
                .map(|(image, page)| Page {
                    image,
                    kind: (image == 0).then_some("FrontCover"),
                    width: page.width,
                    height: page.height,
                })
                .collect(),
        };
        let pages = quick_xml::se::to_string_with_root("Pages", &pages).expect("pages serialize");
        // Its elements in any order, as Kavita and Komga read them, so the
        // derived ones follow the fields rather than sit in the schema's place.
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ComicInfo \
             xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" \
             xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">{inside}\
             <PageCount>{count}</PageCount>{pages}</ComicInfo>\n"
        )
    }
}

/// An element's text, or `None` for one holding elements or nothing.
struct Element(Option<String>);

impl<'de> Deserialize<'de> for Element {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> de::Visitor<'de> for Visitor {
            type Value = Element;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("an element")
            }
            fn visit_str<E: de::Error>(self, text: &str) -> Result<Element, E> {
                Ok(Element(Some(text.to_owned())))
            }
            fn visit_string<E: de::Error>(self, text: String) -> Result<Element, E> {
                Ok(Element(Some(text)))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Element, E> {
                Ok(Element(None))
            }
            // quick-xml gives an element as a map, its text under `$text`.
            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Element, A::Error> {
                let mut text = None;
                while let Some(key) = map.next_key::<String>()? {
                    if key == "$text" || key == "$value" {
                        text = map.next_value::<Element>()?.0;
                    } else {
                        map.next_value::<de::IgnoredAny>()?;
                    }
                }
                Ok(Element(text))
            }
            fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Element, A::Error> {
                while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                Ok(Element(None))
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comicinfo_reads_its_fields_and_names_what_it_left_out() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<ComicInfo xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <Title>Chapter 3 &amp; more</Title>
  <Series>Some Series</Series>
  <Number>3.5</Number>
  <Volume>-1</Volume>
  <Year></Year>
  <Count>12</Count>
  <CommunityRating>4.5</CommunityRating>
  <LanguageISO>ja</LanguageISO>
  <Manga>YesAndRightToLeft</Manga>
  <AgeRating>Teen</AgeRating>
  <LocalizedSeries>Alguna Serie</LocalizedSeries>
  <PageCount>2</PageCount>
  <Pages><Page Image="0" Type="FrontCover"/><Page Image="1"/></Pages>
  <Komga>kept nowhere</Komga>
</ComicInfo>"#;
        let read = ComicInfo::from_xml(xml).expect("it reads");
        assert_eq!(read.dropped, ["Komga"]);
        let info = read.info;
        assert_eq!(info.title.as_deref(), Some("Chapter 3 & more"));
        assert_eq!(info.number.as_deref(), Some("3.5"));
        assert_eq!((info.volume, info.year, info.count), (None, None, Some(12)));
        assert_eq!(info.community_rating, Some(4.5));
        assert_eq!(info.language_iso.as_deref(), Some("ja"));
        assert_eq!(info.manga, Some(Manga::YesAndRightToLeft));
        assert_eq!(info.age_rating, Some(AgeRating::Teen));
        assert_eq!(info.localized_series.as_deref(), Some("Alguna Serie"));
    }

    #[test]
    fn a_value_of_the_wrong_kind_fails_the_read() {
        let error =
            ComicInfo::from_xml("<ComicInfo><Year>soon</Year></ComicInfo>").expect_err("refused");
        assert!(error.contains("Year"), "{error}");
        assert!(ComicInfo::from_xml("<ComicInfo><Manga>Maybe</Manga></ComicInfo>").is_err());
        assert!(ComicInfo::from_xml("not xml").is_err());
    }

    #[test]
    fn what_it_writes_reads_back_with_its_pages() {
        let info = ComicInfo {
            title: Some("A <title>".to_owned()),
            volume: Some(2),
            age_rating: Some(AgeRating::Everyone10),
            gtin: Some("9781234567897".to_owned()),
            ..ComicInfo::default()
        };
        let pages = [
            PageInfo {
                width: 800,
                height: 1200,
            },
            PageInfo {
                width: 1600,
                height: 1200,
            },
        ];
        let xml = info.to_xml(&pages);
        assert!(xml.contains("<PageCount>2</PageCount>"), "{xml}");
        assert!(
            xml.contains(
                r#"<Page Image="0" Type="FrontCover" ImageWidth="800" ImageHeight="1200"/>"#
            ),
            "{xml}"
        );
        assert!(xml.contains("<AgeRating>Everyone 10+</AgeRating>"), "{xml}");
        let read = ComicInfo::from_xml(&xml).expect("it reads back");
        assert_eq!((read.info, read.dropped), (info, Vec::new()));
        // A book with no metadata still lists its pages.
        assert!(
            ComicInfo::default()
                .to_xml(&pages)
                .contains("<PageCount>2</PageCount>")
        );
    }
}
