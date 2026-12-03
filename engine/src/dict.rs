//! Word definitions from the Free Dictionary API (dictionaryapi.dev, built from Wiktionary).
//! The engine doesn't fetch: each platform downloads `lookup_url` and hands the body to `parse`.

/// One meaning of a word.
#[derive(Clone, Debug, PartialEq)]
pub struct Sense {
    /// "noun", "verb"...
    pub part_of_speech: String,
    pub definition: String,
    /// a usage example, when the dictionary has one
    pub example: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    pub word: String,
    /// pronunciation, e.g. "/ˈɡɑːdn/"
    pub phonetic: String,
    pub senses: Vec<Sense>,
}

/// The word as looked up: surrounding punctuation removed, lowercase ("Gardens," -> "gardens").
pub fn clean_word(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'' && c != '’')
        .trim_matches(|c: char| c == '\'' || c == '’' || c == '-')
        .replace('’', "'")
        .to_lowercase()
}

/// Where to fetch the English definition of `word` (None when nothing is left to look up).
pub fn lookup_url(word: &str) -> Option<String> {
    let w = clean_word(word);
    if w.is_empty() {
        return None;
    }
    let enc: String = w.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect();
    Some(format!("https://api.dictionaryapi.dev/api/v2/entries/en/{enc}"))
}

/// Read the API's answer: up to `max` senses, a few per part of speech so verbs and nouns both show.
pub fn parse(word: &str, body: &str, max: usize) -> Result<Definition, String> {
    let w = clean_word(word);
    let none = || format!("No definition found for “{w}”");
    let j = crate::json::parse(body).map_err(|_| none())?;
    let entries = j.arr();
    let first = entries.first().ok_or_else(none)?;
    let phonetic = first.get("phonetic").str().map(str::to_string)
        .or_else(|| first.get("phonetics").arr().iter().find_map(|p| p.get("text").str().map(str::to_string)))
        .unwrap_or_default();
    let mut senses = vec![];
    for e in entries {
        for m in e.get("meanings").arr() {
            let pos = m.get("partOfSpeech").str().unwrap_or("").to_string();
            for d in m.get("definitions").arr().iter().take(2) {
                if senses.len() >= max {
                    break;
                }
                if let Some(def) = d.get("definition").str() {
                    senses.push(Sense { part_of_speech: pos.clone(), definition: def.to_string(),
                                        example: d.get("example").str().unwrap_or("").to_string() });
                }
            }
        }
    }
    if senses.is_empty() {
        return Err(none());
    }
    Ok(Definition { word: first.get("word").str().unwrap_or(&w).to_string(), phonetic, senses })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_definition() {
        let body = r#"[{"word":"garden","phonetic":"/ˈɡɑːdn/","meanings":[
            {"partOfSpeech":"noun","definitions":[{"definition":"An outdoor area with plants.","example":"a rose garden"},
                                                  {"definition":"A grounds."},{"definition":"Third, skipped."}]},
            {"partOfSpeech":"verb","definitions":[{"definition":"To grow plants."}]}]}]"#;
        let d = parse("Gardens,", body, 5).unwrap();
        assert_eq!(d.phonetic, "/ˈɡɑːdn/");
        assert_eq!(d.senses.len(), 3, "two per part of speech");
        assert_eq!(d.senses[0].example, "a rose garden");
        assert_eq!(d.senses[2].part_of_speech, "verb");
        assert!(parse("zzz", r#"{"title":"No Definitions Found"}"#, 5).is_err());
        assert_eq!(clean_word("“Alice’s"), "alice's");
        assert_eq!(lookup_url("Café").unwrap(), "https://api.dictionaryapi.dev/api/v2/entries/en/caf%C3%A9");
    }
}
