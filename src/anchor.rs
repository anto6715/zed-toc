use std::collections::HashMap;

pub fn slugify(text: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;

    for ch in text.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(ch);
        } else if ch.is_whitespace() || ch == '-' {
            pending_dash = true;
        }
    }

    if slug.is_empty() {
        "section".to_string()
    } else {
        slug
    }
}

pub fn unique_slug(base: &str, seen: &mut HashMap<String, usize>) -> String {
    let count = seen.entry(base.to_string()).or_insert(0);
    let slug = if *count == 0 {
        base.to_string()
    } else {
        format!("{base}-{count}")
    };
    *count += 1;
    slug
}

#[cfg(test)]
mod tests {
    use super::{slugify, unique_slug};
    use std::collections::HashMap;

    #[test]
    fn slugify_keeps_unicode_and_strips_punctuation() {
        assert_eq!(slugify("Caffè? déjà vu!"), "caffè-déjà-vu");
    }

    #[test]
    fn slugify_collapses_spaces_and_hyphens() {
        assert_eq!(slugify("Hello   world -- again"), "hello-world-again");
    }

    #[test]
    fn unique_slug_suffixes_duplicates() {
        let mut seen = HashMap::new();

        assert_eq!(unique_slug("usage", &mut seen), "usage");
        assert_eq!(unique_slug("usage", &mut seen), "usage-1");
        assert_eq!(unique_slug("usage", &mut seen), "usage-2");
    }
}
