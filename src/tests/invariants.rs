use std::collections::BTreeSet;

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

#[test]
fn the_diagram_of_runs_shows_the_transitions_of_the_code() {
    let page = include_str!("../../docs/invariants.md");
    let (_, diagram) = page.split_once("[*] --> BeforeCode\n").unwrap();
    let (diagram, _) = diagram.split_once("```").unwrap();
    let drawn: BTreeSet<String> = diagram.lines().map(|line| line.trim().into()).collect();
    let coded: BTreeSet<String> = STATES
        .iter()
        .flat_map(|&state| INPUTS.iter().filter_map(move |&input| arrow(state, input)))
        .collect();
    assert_eq!(drawn, coded);
    for id in coded.iter().flat_map(|arrow| arrow.split([' ', ':'])) {
        let anchor = format!("<a id=\"{}\"></a>`{id}`", id.to_lowercase());
        assert!(
            id.is_empty() || id == "-->" || page.contains(&anchor),
            "{id}"
        );
    }
}
