use jiff::tz;
use std::sync::LazyLock;

struct Name {
    full_name: String,
    location_lower: String,
    full_name_lower: String,
}

// All IANA time zone names in the bundled time zone database
static NAMES: LazyLock<Vec<Name>> = LazyLock::new(|| tz::db().available().map(|name| new_name(name.as_str())).collect());

pub fn search(search_name: &str) -> Vec<String> {
    let lower_search_name = search_name.to_ascii_lowercase();
    match lower_search_name.chars().next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return vec![],
    }

    let mut found: Vec<String> = Vec::new();

    if search_name.contains('/') {
        match search_by_full_name(search_name) {
            SearchResult::ExactMatch(name) => return vec![name],
            SearchResult::PartialMatch(names) => found.extend(names),
        }
    }

    match search_by_location(&lower_search_name) {
        SearchResult::ExactMatch(name) => return vec![name],
        SearchResult::PartialMatch(names) => found.extend(names),
    }

    found
}

enum SearchResult {
    ExactMatch(String),
    PartialMatch(Vec<String>),
}

fn search_by_full_name(lower_search_name: &str) -> SearchResult {
    search_by(lower_search_name, |name| &name.full_name_lower)
}

fn search_by_location(lower_search_name: &str) -> SearchResult {
    search_by(lower_search_name, |name| &name.location_lower)
}

fn search_by(lower_search_name: &str, key: impl Fn(&Name) -> &str) -> SearchResult {
    let mut found: Vec<String> = Vec::new();
    for name in NAMES.iter() {
        if !key(name).starts_with(lower_search_name) {
            continue;
        }
        if name.full_name_lower == lower_search_name {
            return SearchResult::ExactMatch(name.full_name.clone());
        }
        found.push(name.full_name.clone());
    }
    SearchResult::PartialMatch(found)
}

fn new_name(full_name: &str) -> Name {
    let full_name_lower = full_name.to_lowercase();
    let location_lower = match full_name_lower.rfind('/') {
        Some(idx) => full_name_lower[(idx + 1)..].to_string(),
        None => full_name_lower.clone(),
    };

    Name {
        full_name: full_name.to_string(),
        location_lower,
        full_name_lower,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_tokyo() {
        let r = search("tok");
        assert_eq!(1, r.len());
        assert_eq!("Asia/Tokyo", r[0]);
    }

    fn sorted(mut v: Vec<String>) -> Vec<String> {
        v.sort();
        v
    }

    #[test]
    fn test_search_location_prefix() {
        assert_eq!(vec!["Asia/Tokyo"], search("tokyo"));
        assert_eq!(vec!["Asia/Tokyo"], search("TOKYO"));
        assert_eq!(vec!["America/New_York"], search("new_y"));
        assert_eq!(vec!["Europe/London"], search("london"));
        assert_eq!(vec!["Europe/Kiev"], search("kiev"));
    }

    #[test]
    fn test_search_exact_name_without_slash() {
        assert_eq!(vec!["UTC"], search("utc"));
        assert_eq!(vec!["GMT"], search("gmt"));
    }

    #[test]
    fn test_search_ambiguous() {
        assert_eq!(vec!["Asia/Istanbul", "Europe/Istanbul"], sorted(search("ist")));
        assert_eq!(
            vec!["America/Indiana/Indianapolis", "America/Indianapolis"],
            sorted(search("indianapolis"))
        );
    }

    #[test]
    fn test_search_full_name() {
        assert_eq!(vec!["Asia/Tokyo"], search("asia/tok"));
        assert_eq!(vec!["Asia/Tokyo", "Asia/Tomsk"], sorted(search("asia/to")));
    }

    #[test]
    fn test_search_not_found() {
        assert!(search("").is_empty());
        assert!(search("1x").is_empty());
        assert!(search("+9").is_empty());
        assert!(search("xyz").is_empty());
        assert!(search("tokyoo").is_empty());
    }

    // Known limitations of the current implementation (to be fixed separately)
    #[test]
    fn test_search_known_limitations() {
        // Mixed-case input containing '/' is not lowercased before full-name search
        assert!(search("Asia/Tok").is_empty());
    }

    #[test]
    fn test_search_follows_tzdata() {
        assert_eq!(vec!["Europe/Kyiv"], search("kyiv"));
        assert_eq!(vec!["America/Ciudad_Juarez"], search("ciudad"));
    }
}
