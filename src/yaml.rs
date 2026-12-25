// tree-sitter aborts the process when the YAML scanner has more open levels than
// fit in its state of 1024 bytes. A column may open two levels: a map and a list.
const MAX_COLUMNS: usize = 125;

pub fn is_too_deep(source: &str) -> bool {
    let mut open: Vec<usize> = Vec::new();
    source.split(['\n', '\r']).any(|line| {
        columns(line).any(|column| {
            while open.last().is_some_and(|last| *last >= column) {
                open.pop();
            }
            open.push(column);
            open.len() > MAX_COLUMNS
        })
    })
}

fn columns(line: &str) -> impl Iterator<Item = usize> + '_ {
    let blank = [' ', '\t'];
    std::iter::successors(Some(line.trim_start_matches(blank)), move |rest| {
        rest.strip_prefix(['-', '?', ':'])
            .filter(|after| after.starts_with(blank))
            .map(|after| after.trim_start_matches(blank))
    })
    .take_while(|rest| !rest.is_empty() && !rest.starts_with('#'))
    .map(|rest| line.len() - rest.len())
}

#[cfg(test)]
mod tests {
    use super::{MAX_COLUMNS, is_too_deep};
    use crate::extract::extract;
    use crate::language::Language;

    fn nested(levels: usize) -> [String; 3] {
        let maps = (0..levels).map(|level| format!("{}a:\n", " ".repeat(level)));
        let lists = (0..levels).map(|level| {
            let indent = " ".repeat(level);
            format!("{indent}a:\n{indent}-\n")
        });
        [
            maps.collect(),
            lists.collect(),
            "- ".repeat(levels - 1) + "a\n",
        ]
    }

    #[test]
    fn the_deepest_accepted_nesting_is_read() {
        for source in nested(MAX_COLUMNS) {
            assert!(!is_too_deep(&source));
            assert_eq!(extract(&source, Language::Yaml).comments, []);
        }
        for source in nested(MAX_COLUMNS + 1) {
            assert!(is_too_deep(&source));
        }
    }

    #[test]
    fn only_open_levels_count() {
        let sibling = nested(MAX_COLUMNS - 1)[0].clone();
        assert!(!is_too_deep(&sibling.repeat(3)));
        for line in ["- - - # ", "a - - ", "--- --- ", "-a "] {
            assert!(!is_too_deep(&format!("{line}{}", "- ".repeat(200))));
        }
        for line in ["", "# a"] {
            let lines = (0..200).map(|indent| format!("{}{line}\n", " ".repeat(indent)));
            assert!(!is_too_deep(&lines.collect::<String>()));
        }
        for line in ["? ", ": ", "-\t"] {
            assert!(is_too_deep(&(line.repeat(200) + "a")));
        }
    }
}
