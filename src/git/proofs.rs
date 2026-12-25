use super::*;

const RANGES: usize = 2;

fn any_ranges_before(limit: usize) -> Vec<(usize, usize)> {
    let mut ranges = Vec::with_capacity(RANGES + 1);
    ranges.extend(kani::any::<[(usize, usize); RANGES]>());
    ranges.truncate(kani::any());
    kani::assume(are_ordered(&ranges));
    kani::assume(ranges.iter().all(|range| range.1 < limit));
    ranges
}

fn are_ordered(ranges: &[(usize, usize)]) -> bool {
    ranges.iter().all(|range| range.0 <= range.1)
        && ranges.windows(2).all(|pair| pair[0].1 < pair[1].0)
}

#[kani::proof]
#[kani::unwind(5)]
fn extending_records_the_added_line_and_nothing_else() {
    let number = kani::any();
    let line = kani::any();
    let mut ranges = any_ranges_before(number);
    let before = ranges
        .iter()
        .any(|range| range.0 <= line && line <= range.1);
    extend(&mut ranges, number);
    assert!(are_ordered(&ranges));
    assert!(Lines::Ranges(ranges).touch(line, line) == (before || line == number));
}

#[kani::proof]
#[kani::unwind(5)]
fn a_comment_is_touched_exactly_when_one_of_its_lines_is() {
    let ranges = any_ranges_before(usize::MAX);
    let (first, last): (usize, usize) = kani::any();
    kani::assume(first <= last);
    let start = |index: usize| ranges.get(index).map_or(first, |range| range.0.max(first));
    let nearest = [start(0), start(1)];
    let lines = Lines::Ranges(ranges);
    let line = kani::any();
    if first <= line && line <= last && lines.touch(line, line) {
        assert!(lines.touch(first, last));
    }
    if lines.touch(first, last) {
        assert!(
            nearest
                .iter()
                .any(|&line| line <= last && lines.touch(line, line))
        );
    }
}

#[kani::proof]
fn octal_reads_exactly_the_digits_git_writes() {
    let digits: [u8; 3] = kani::any();
    let byte: u8 = kani::any();
    let written = [b'0' + byte / 64, b'0' + byte / 8 % 8, b'0' + byte % 8];
    assert!((octal(digits) == Some(byte)) == (digits == written));
}

#[kani::proof]
fn a_hunk_numbers_its_lines_inside_the_range_it_announces() {
    let (start, count): (usize, usize) = kani::any();
    let Some(opened) = Hunk::new(start, count) else {
        return;
    };
    assert!(opened.number == start && opened.left == count);
    let end = start + count;
    let mut hunk = Hunk {
        left: kani::any_where(|left| 0 < *left && *left <= count),
        number: kani::any(),
    };
    kani::assume(hunk.number >= start && hunk.number.checked_add(hunk.left) == Some(end));
    let read = hunk.read(kani::any());
    assert!(hunk.number.checked_add(hunk.left) == Some(end));
    if let Some(number) = read {
        assert!(start <= number && number < end);
        assert!(number < hunk.number);
    }
}
