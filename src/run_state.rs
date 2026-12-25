#[cfg(kani)]
mod proofs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
#[expect(
    clippy::enum_variant_names,
    reason = "the variants are the ids in docs/invariants.md"
)]
pub enum State {
    BeforeCode,
    RunBeforeCode,
    AfterCode,
    RunAfterCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Input {
    LineComment,
    Directive,
    OtherComment,
    Opening,
    Blank,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Header,
    Reason,
    Ordinary,
}

impl State {
    pub fn next(self, input: Input) -> (Self, Option<End>) {
        let before_code = matches!(self, Self::BeforeCode | Self::RunBeforeCode);
        let next = match (input, before_code) {
            (Input::LineComment, true) => Self::RunBeforeCode,
            (Input::LineComment, false) => Self::RunAfterCode,
            (Input::Code, _) | (_, false) => Self::AfterCode,
            (_, true) => Self::BeforeCode,
        };
        let end = match input {
            Input::LineComment => None,
            Input::Directive => Some(End::Reason),
            Input::Blank if before_code => Some(End::Header),
            _ => Some(End::Ordinary),
        };
        let in_run = matches!(self, Self::RunBeforeCode | Self::RunAfterCode);
        (next, end.filter(|_| in_run))
    }
}
