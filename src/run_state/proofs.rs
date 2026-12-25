use super::*;

#[derive(Clone, Copy, kani::Arbitrary)]
struct History {
    state: State,
    seen_code: bool,
    comments: usize,
    in_ended_runs: usize,
    in_open_run: usize,
}

impl History {
    fn is_consistent(self) -> bool {
        let open = matches!(self.state, State::RunBeforeCode | State::RunAfterCode);
        let after_code = matches!(self.state, State::AfterCode | State::RunAfterCode);
        after_code == self.seen_code
            && open == (self.in_open_run > 0)
            && self.in_ended_runs.checked_add(self.in_open_run) == Some(self.comments)
    }

    fn read(self, input: Input) -> (Self, Option<End>) {
        let (state, end) = self.state.next(input);
        let mut after = Self { state, ..self };
        after.seen_code |= input == Input::Code;
        if end.is_some() {
            after.in_ended_runs += after.in_open_run;
            after.in_open_run = 0;
        }
        if input == Input::LineComment {
            after.comments += 1;
            after.in_open_run += 1;
        }
        (after, end)
    }
}

fn any_history() -> History {
    kani::any_where(|history: &History| history.is_consistent() && history.comments < usize::MAX)
}

#[kani::proof]
fn a_file_starts_consistent() {
    let start = History {
        state: State::BeforeCode,
        seen_code: false,
        comments: 0,
        in_ended_runs: 0,
        in_open_run: 0,
    };
    assert!(start.is_consistent());
}

#[kani::proof]
fn every_line_comment_is_in_exactly_one_run() {
    let before = any_history();
    let (after, end) = before.read(kani::any());
    assert!(after.is_consistent());
    assert!(end.is_none() || before.in_open_run > 0);
}

#[kani::proof]
fn no_run_is_left_open_at_the_end_of_a_file() {
    let (after, _) = any_history().read(Input::Blank);
    assert!(after.in_ended_runs == after.comments);
}

#[kani::proof]
fn a_header_ends_at_a_blank_line_before_any_code() {
    let before = any_history();
    let input = kani::any();
    let (_, end) = before.read(input);
    let is_header = before.in_open_run > 0 && !before.seen_code && input == Input::Blank;
    assert!((end == Some(End::Header)) == is_header);
}
