/// The text in lines that are at most this wide, and at most so many of them. When there's more, the last one ends in "…".
pub fn wrap(text: &str, widest: i32, most: usize, mut width: impl FnMut(&str) -> i32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for paragraph in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let longer = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
            if width(&longer) <= widest {
                line = longer;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            // A word that's too long on its own goes on in the next line.
            for letter in word.chars() {
                line.push(letter);
                if width(&line) > widest && line.chars().count() > 1 {
                    line.pop();
                    lines.push(std::mem::replace(&mut line, letter.into()));
                }
                if lines.len() > most {
                    break;
                }
            }
            if lines.len() > most {
                break;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        if lines.len() > most {
            lines.truncate(most);
            if let Some(last) = lines.last_mut() {
                *last = cut(&format!("{last} …"), widest, width);
            }
            break;
        }
    }
    lines
}

/// On one line. When it doesn't fit, it ends in "…".
pub fn cut(text: &str, widest: i32, mut width: impl FnMut(&str) -> i32) -> String {
    if width(text) <= widest {
        return text.to_owned();
    }
    let mut kept = text.trim_end_matches(['…', ' ']).to_owned();
    while !kept.is_empty() && width(&format!("{kept}…")) > widest {
        kept.pop();
    }
    format!("{}…", kept.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter is 7 wide.
    fn width(text: &str) -> i32 {
        text.chars().count() as i32 * 7
    }

    #[test]
    fn long_text_goes_on_in_the_next_line_and_loses_nothing() {
        let text = format!("line 5: {} and {}", "some words ".repeat(12).trim(), "x".repeat(150));
        let lines = wrap(&text, 420, 50, width);
        assert!(lines.len() > 3 && lines.iter().all(|line| width(line) <= 420), "{lines:?}");
        let letters = |text: &str| text.replace(' ', "");
        assert_eq!(letters(&lines.concat()), letters(&text));
        assert_eq!(wrap("one\n\n  two  ", 420, 50, width), ["one", "two"]);
        assert_eq!(wrap(" \n ", 420, 50, width), [""; 0]);
    }

    #[test]
    fn what_doesnt_fit_ends_in_dots() {
        assert_eq!(wrap("aaa bbb ccc ddd", 21, 2, width), ["aaa", "bb…"]);
        assert_eq!(wrap("one\ntwo\nthree", 70, 2, width), ["one", "two …"]);
        assert_eq!(wrap(&"y".repeat(1000), 70, 3, width).last().unwrap(), "yyyyyyyyy…");
        assert_eq!([cut("short", 70, width), cut("a bit longer", 70, width)], ["short", "a bit lon…"]);
        // Even when nothing fits, it ends.
        assert_eq!(wrap("abc", 1, 2, width).len(), 2);
    }
}
