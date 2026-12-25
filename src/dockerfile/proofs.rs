use super::*;

#[derive(Clone, Copy, kani::Arbitrary)]
struct History {
    state: State,
    in_instruction: bool,
    announced: usize,
    ended: usize,
}

impl History {
    fn left(self) -> usize {
        self.announced - self.ended
    }

    fn is_consistent(self) -> bool {
        self.ended <= self.announced
            && (self.state == State::Heredoc) == (self.left() > 0)
            && (self.state == State::Continued) == self.in_instruction
    }

    fn read(self, input: Input, heredocs: usize) -> Self {
        let mut after = self;
        after.state = self.state.next(input);
        match input {
            Input::Continues => after.in_instruction = true,
            Input::Ends { .. } => {
                after.in_instruction = false;
                after.announced += heredocs;
            }
            Input::Delimiter { .. } => after.ended += 1,
            Input::Comment | Input::Blank | Input::Body => {}
        }
        after
    }
}

fn any_step() -> (History, Input, usize) {
    let before: History = kani::any_where(|history: &History| history.is_consistent());
    let input = kani::any();
    let heredocs: usize = kani::any();
    kani::assume(before.announced.checked_add(heredocs).is_some());
    let in_heredoc = matches!(input, Input::Body | Input::Delimiter { .. });
    kani::assume(in_heredoc == (before.state == State::Heredoc));
    kani::assume(match input {
        Input::Ends { heredocs: any } => any == (heredocs > 0),
        Input::Delimiter { last } => last == (before.left() == 1),
        _ => true,
    });
    (before, input, heredocs)
}

#[kani::proof]
fn a_dockerfile_starts_consistent() {
    let start = History {
        state: State::Instruction,
        in_instruction: false,
        announced: 0,
        ended: 0,
    };
    assert!(start.is_consistent());
}

#[kani::proof]
fn heredocs_are_open_until_each_one_has_ended() {
    let (before, input, heredocs) = any_step();
    assert!(before.read(input, heredocs).is_consistent());
}

#[kani::proof]
fn comments_and_blank_lines_never_end_an_instruction() {
    let state: State = kani::any();
    assert!(state.next(Input::Comment) == state);
    assert!(state.next(Input::Blank) == state);
}
