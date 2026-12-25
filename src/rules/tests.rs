use super::*;
use crate::extract::extract;

#[test]
fn removing_comments_keeps_the_code_and_every_line_break() {
    let mut sources = vec![String::new()];
    let mut from = 0;
    for _ in 0..4 {
        let to = sources.len();
        for index in from..to {
            for character in ['a', '\n', '値'] {
                sources.push(format!("{}{character}", sources[index]));
            }
        }
        from = to;
    }
    let template = extract("# a\n", Language::Toml).comments.remove(0);
    for source in &sources {
        let bounds: Vec<usize> = (0..=source.len())
            .filter(|&index| source.is_char_boundary(index))
            .collect();
        let comments: Vec<Comment> = bounds
            .iter()
            .flat_map(|&start| bounds.iter().map(move |&end| start..end))
            .filter(|span| span.start <= span.end)
            .map(|span| Comment {
                span,
                ..template.clone()
            })
            .collect();
        for first in &comments {
            let in_order = |second: &&Comment| first.span.start <= second.span.start;
            for second in comments.iter().filter(in_order) {
                let expected: String = source
                    .char_indices()
                    .filter(|(index, character)| {
                        let commented = first.span.contains(index) || second.span.contains(index);
                        !commented || *character == '\n'
                    })
                    .map(|(_, character)| character)
                    .collect();
                let code = without_comments(source, &[first.clone(), second.clone()]);
                assert_eq!(
                    code, expected,
                    "{source:?} {:?} {:?}",
                    first.span, second.span
                );
            }
        }
    }
}
