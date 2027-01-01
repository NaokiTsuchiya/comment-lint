use std::collections::BTreeSet;

use crate::dockerfile;
use crate::run_state::{Input, State};

const STATES: [State; 4] = [
    State::BeforeCode,
    State::RunBeforeCode,
    State::AfterCode,
    State::RunAfterCode,
];
const INPUTS: [Input; 6] = [
    Input::LineComment,
    Input::Directive,
    Input::OtherComment,
    Input::Opening,
    Input::Blank,
    Input::Code,
];

fn arrow(state: State, input: Input) -> Option<String> {
    let (next, end) = state.next(input);
    let transition = match (state, next, end) {
        (State::BeforeCode | State::RunBeforeCode, State::AfterCode, _) => "reachCode".to_string(),
        (_, _, Some(end)) => format!("endAs{end:?}"),
        _ if input != Input::LineComment => {
            assert_eq!(state, next);
            return None;
        }
        _ if state == next => "extendRun".to_string(),
        _ => "startRun".to_string(),
    };
    Some(format!("{state:?} --> {next:?}: {transition}"))
}

const PAGE: &str = include_str!("../../docs/invariants.md");

fn assert_drawn(start: &str, coded: &BTreeSet<String>) {
    let (_, diagram) = PAGE.split_once(&format!("[*] --> {start}\n")).unwrap();
    let (diagram, _) = diagram.split_once("```").unwrap();
    let drawn: BTreeSet<String> = diagram.lines().map(|line| line.trim().into()).collect();
    assert_eq!(&drawn, coded);
    for id in coded.iter().flat_map(|arrow| arrow.split([' ', ':'])) {
        let anchor = format!("<a id=\"{}\"></a>`{id}`", id.to_lowercase());
        assert!(
            id.is_empty() || id == "-->" || PAGE.contains(&anchor),
            "{id}"
        );
    }
}

#[test]
fn the_diagram_of_runs_shows_the_transitions_of_the_code() {
    let coded = STATES
        .iter()
        .flat_map(|&state| INPUTS.iter().filter_map(move |&input| arrow(state, input)))
        .collect();
    assert_drawn("BeforeCode", &coded);
}

#[test]
fn the_diagram_of_dockerfiles_shows_the_transitions_of_the_code() {
    use dockerfile::{Input, State};
    let outside = [
        ("", Input::Comment),
        ("", Input::Blank),
        ("continueLine", Input::Continues),
        ("endInstruction", Input::Ends { heredocs: false }),
        ("openHeredocs", Input::Ends { heredocs: true }),
    ];
    let inside = [
        ("", Input::Body),
        ("endHeredoc", Input::Delimiter { last: false }),
        ("endLastHeredoc", Input::Delimiter { last: true }),
    ];
    let mut coded = BTreeSet::new();
    for (state, inputs) in [
        (State::Instruction, &outside[..]),
        (State::Continued, &outside[..]),
        (State::Heredoc, &inside[..]),
    ] {
        for &(transition, input) in inputs {
            let next = state.next(input);
            if transition.is_empty() {
                assert_eq!(next, state);
            } else {
                coded.insert(format!("{state:?} --> {next:?}: {transition}"));
            }
        }
    }
    assert_drawn("Instruction", &coded);
}

#[test]
fn the_table_of_tested_invariants_names_every_property_test() {
    let (_, table) = PAGE
        .split_once("| Invariant | If it breaks | Test |\n")
        .unwrap();
    let (table, _) = table.split_once("\n\n").unwrap();
    let mut listed: Vec<&str> = table
        .lines()
        .skip(1)
        .map(|row| row.rsplit('`').nth(1).unwrap())
        .collect();
    let mut written: Vec<&str> = include_str!("properties.rs")
        .split("#[test]\n")
        .skip(1)
        .map(|test| test.trim_start().strip_prefix("fn ").unwrap())
        .map(|test| test.split_once('(').unwrap().0)
        .collect();
    listed.sort_unstable();
    written.sort_unstable();
    assert_eq!(listed, written);
}
