mod action;

pub(crate) type Pattern = Vec<u8>;

use crate::{dfa::action::Action, error::Error};

pub struct Dfa {
    states: Vec<State>,
}

impl Dfa {
    #[allow(unused)]
    pub(crate) fn new(pattern: &Pattern) -> Result<Self, Error> {
        todo!();
        let states = pattern.iter();
        //.map(|p| State::new(Action::new(*p)))
        //.collect();
        //Ok(Self { states })
    }

    #[allow(unused)]
    pub(crate) fn run(&self, input: &str) -> bool {
        let mut current_states = vec![&self.states[0]];
        let mut unmatched_input = input.clone();
        while current_states.len() > 0 && unmatched_input.len() > 0 {
            let next_char: &str;
            (next_char, unmatched_input) = unmatched_input.split_at(1);
            //let next_states = current_states.iter().map(|s| s.run(next_char)).collect();
            todo!();
            //current_states = next_states;
        }
        let accept_states: Vec<_> = current_states
            .iter()
            .filter(|s| s.action == Action::Accept)
            .collect();
        let accept = unmatched_input.len() == 0 && accept_states.len() > 0;
        accept
    }
}

pub(crate) struct State {
    pub(crate) action: Action,
    pub(crate) next: Vec<State>,
}

impl State {
    pub(crate) fn new(action: Action, next: Vec<State>) -> Self {
        Self { action, next }
    }

    pub(crate) fn run(&self, input: &str) -> Vec<State> {
        let result = match self.action {
            Action::Accept => input.is_empty(),
            Action::MatchSymbol { symbol } => input.starts_with(char::from(symbol)),
            Action::MatchAny => !input.is_empty(),
            Action::Noop => true,
        };
        todo!();
        /*       match result {
            true => self.next.iter().clone(),
            false => vec![],
        */
    }
}
