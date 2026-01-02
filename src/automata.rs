#![allow(dead_code)]

use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RegexAST {
    Empty,
    Char(char),
    Class(Vec<(char, char)>), // Ranges e.g. 'a'..='z'
    Concat(Box<RegexAST>, Box<RegexAST>),
    Union(Box<RegexAST>, Box<RegexAST>),
    Star(Box<RegexAST>),
    Plus(Box<RegexAST>),
    Question(Box<RegexAST>),
}

pub struct RegexParser {
    input: Vec<char>,
    pos: usize,
    definitions: HashMap<String, RegexAST>,
}

impl RegexParser {
    pub fn new(definitions: HashMap<String, RegexAST>) -> Self {
        Self {
            input: Vec::new(),
            pos: 0,
            definitions,
        }
    }

    pub fn parse(&mut self, pattern: &str) -> Result<RegexAST, String> {
        self.input = pattern.chars().collect();
        self.pos = 0;
        self.parse_union()
    }

    fn peek(&self) -> Option<char> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }

    fn advance(&mut self) -> Option<char> {
        if self.pos < self.input.len() {
            let c = self.input[self.pos];
            self.pos += 1;
            Some(c)
        } else {
            None
        }
    }

    fn match_char(&mut self, c: char) -> bool {
        if let Some(pc) = self.peek() {
            if pc == c {
                self.advance();
                return true;
            }
        }
        false
    }

    // Union: Term | Union
    fn parse_union(&mut self) -> Result<RegexAST, String> {
        let left = self.parse_concat()?;
        if self.match_char('|') {
            let right = self.parse_union()?;
            Ok(RegexAST::Union(Box::new(left), Box::new(right)))
        } else {
            Ok(left)
        }
    }

    // Concat: Factor Concat
    fn parse_concat(&mut self) -> Result<RegexAST, String> {
        let mut left = self.parse_factor()?;

        // While we have more factors (not | or ) or end)
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let right = self.parse_factor()?;
            left = RegexAST::Concat(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    // Factor: Atom Quantifier?
    fn parse_factor(&mut self) -> Result<RegexAST, String> {
        let atom = self.parse_atom()?;
        if self.match_char('*') {
            Ok(RegexAST::Star(Box::new(atom)))
        } else if self.match_char('+') {
            Ok(RegexAST::Plus(Box::new(atom)))
        } else if self.match_char('?') {
            Ok(RegexAST::Question(Box::new(atom)))
        } else {
            Ok(atom)
        }
    }

    fn parse_atom(&mut self) -> Result<RegexAST, String> {
        match self.peek() {
            Some('(') => {
                self.advance();
                let expr = self.parse_union()?;
                if !self.match_char(')') {
                    return Err("Expected ')'".to_string());
                }
                Ok(expr)
            }
            Some('[') => self.parse_class(),
            Some('{') => self.parse_reference(),
            Some('"') => self.parse_string_literal(),
            Some('\\') => {
                self.advance();
                if let Some(c) = self.advance() {
                    Ok(RegexAST::Char(c))
                } else {
                    Err("Unexpected end of pattern after \\".to_string())
                }
            }
            Some(c) => {
                if ".+*?|()".contains(c) {
                     // Special chars should be handled by caller or escaped,
                     // but here we are in atom, so if it's a special char that wasn't handled by factor/union, it might be an error or literal depending on context.
                     // Actually . is special (any char), others are operators.
                     if c == '.' {
                         self.advance();
                         // Dot matches any char (simplified: range 0..max)
                         // For simplicity, let's say it matches printable ASCII for now or implement Any
                         Ok(RegexAST::Class(vec![('\0', '\u{10FFFF}')]))
                     } else {
                         Err(format!("Unexpected character '{}'", c))
                     }
                } else {
                    self.advance();
                    Ok(RegexAST::Char(c))
                }
            }
            None => Ok(RegexAST::Empty), // Or error?
        }
    }

    fn parse_class(&mut self) -> Result<RegexAST, String> {
        self.advance(); // eat '['
        let mut ranges = Vec::new();
        let _negate = self.match_char('^'); // TODO: Implement negation logic in AST or NFA

        while let Some(c) = self.peek() {
            if c == ']' {
                break;
            }
            self.advance();

            // Check for range a-z
            if self.peek() == Some('-') {
                let start = c;
                self.advance(); // eat '-'
                if let Some(end) = self.advance() {
                    ranges.push((start, end));
                } else {
                    return Err("Unexpected end of class".to_string());
                }
            } else {
                ranges.push((c, c));
            }
        }

        if !self.match_char(']') {
            return Err("Expected ']'".to_string());
        }

        // TODO: Handle negation properly. For now, ignoring it or we need a NegatedClass AST node.
        // Assuming simple positive classes for the example.
        Ok(RegexAST::Class(ranges))
    }

    fn parse_reference(&mut self) -> Result<RegexAST, String> {
        self.advance(); // eat '{'
        let mut name = String::new();
        while let Some(c) = self.peek() {
            if c == '}' {
                break;
            }
            name.push(c);
            self.advance();
        }
        if !self.match_char('}') {
            return Err("Expected '}'".to_string());
        }

        self.definitions.get(&name).cloned().ok_or_else(|| format!("Undefined reference: {}", name))
    }

    fn parse_string_literal(&mut self) -> Result<RegexAST, String> {
        self.advance(); // eat '"'
        let mut ast = RegexAST::Empty;

        while let Some(c) = self.peek() {
            if c == '"' {
                break;
            }
            let char_ast = if c == '\\' {
                self.advance();
                if let Some(escaped) = self.advance() {
                    RegexAST::Char(escaped)
                } else {
                    return Err("Unexpected end of string literal".to_string());
                }
            } else {
                self.advance();
                RegexAST::Char(c)
            };

            if ast == RegexAST::Empty {
                ast = char_ast;
            } else {
                ast = RegexAST::Concat(Box::new(ast), Box::new(char_ast));
            }
        }

        if !self.match_char('"') {
            return Err("Expected '\"'".to_string());
        }
        Ok(ast)
    }
}

// NFA Implementation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StateId(usize);

struct State {
    transitions: Vec<(Option<char>, StateId)>, // None for epsilon
    range_transitions: Vec<((char, char), StateId)>,
    accepting: bool,
    token_type: Option<String>, // If accepting, which token?
}

pub struct NFA {
    states: Vec<State>,
    start: StateId,
}

impl NFA {
    pub fn new() -> Self {
        let start = StateId(0);
        NFA {
            states: vec![State {
                transitions: Vec::new(),
                range_transitions: Vec::new(),
                accepting: false,
                token_type: None,
            }],
            start,
        }
    }

    fn add_state(&mut self) -> StateId {
        let id = StateId(self.states.len());
        self.states.push(State {
            transitions: Vec::new(),
            range_transitions: Vec::new(),
            accepting: false,
            token_type: None,
        });
        id
    }

    fn add_transition(&mut self, from: StateId, to: StateId, input: Option<char>) {
        self.states[from.0].transitions.push((input, to));
    }

    fn add_range_transition(&mut self, from: StateId, to: StateId, range: (char, char)) {
        self.states[from.0].range_transitions.push((range, to));
    }

    pub fn from_ast(ast: &RegexAST) -> Self {
        let mut nfa = NFA::new();
        let (start, end) = nfa.compile(ast);
        // We need to connect the internal start to the NFA's start if needed,
        // but compile returns a fragment.
        // Let's make NFA's start be the fragment's start.
        // But NFA::new creates state 0.
        // Let's just use the fragment.
        nfa.start = start;
        nfa.states[end.0].accepting = true;
        nfa
    }

    // Returns (start, end) of the fragment
    fn compile(&mut self, ast: &RegexAST) -> (StateId, StateId) {
        match ast {
            RegexAST::Empty => {
                let start = self.add_state();
                let end = self.add_state();
                self.add_transition(start, end, None);
                (start, end)
            }
            RegexAST::Char(c) => {
                let start = self.add_state();
                let end = self.add_state();
                self.add_transition(start, end, Some(*c));
                (start, end)
            }
            RegexAST::Class(ranges) => {
                let start = self.add_state();
                let end = self.add_state();
                for range in ranges {
                    self.add_range_transition(start, end, *range);
                }
                (start, end)
            }
            RegexAST::Concat(left, right) => {
                let (s1, e1) = self.compile(left);
                let (s2, e2) = self.compile(right);
                self.add_transition(e1, s2, None);
                (s1, e2)
            }
            RegexAST::Union(left, right) => {
                let start = self.add_state();
                let end = self.add_state();
                let (s1, e1) = self.compile(left);
                let (s2, e2) = self.compile(right);

                self.add_transition(start, s1, None);
                self.add_transition(start, s2, None);
                self.add_transition(e1, end, None);
                self.add_transition(e2, end, None);
                (start, end)
            }
            RegexAST::Star(inner) => {
                let start = self.add_state();
                let end = self.add_state();
                let (s, e) = self.compile(inner);

                self.add_transition(start, s, None);
                self.add_transition(start, end, None);
                self.add_transition(e, s, None);
                self.add_transition(e, end, None);
                (start, end)
            }
            RegexAST::Plus(inner) => {
                let (s, e) = self.compile(inner);
                self.add_transition(e, s, None);
                (s, e)
            }
            RegexAST::Question(inner) => {
                let start = self.add_state();
                let end = self.add_state();
                let (s, e) = self.compile(inner);

                self.add_transition(start, s, None);
                self.add_transition(start, end, None);
                self.add_transition(e, end, None);
                (start, end)
            }
        }
    }
}

// DFA Implementation
#[derive(Debug)]
pub struct DFA {
    pub states: Vec<DFAState>,
    pub start: usize,
}

#[derive(Debug)]
pub struct DFAState {
    pub transitions: HashMap<char, usize>,
    pub accepting: Option<String>, // Token type if accepting
}

impl DFA {
    pub fn from_nfa(nfa: &NFA, token_name: Option<String>) -> Self {
        // Subset construction
        let mut dfa_states = Vec::new();
        let mut state_map: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut queue = VecDeque::new();

        let start_closure = Self::epsilon_closure(nfa, vec![nfa.start.0]);
        let start_key = Self::canonical_key(&start_closure);

        let start_id = 0;
        dfa_states.push(DFAState {
            transitions: HashMap::new(),
            accepting: if start_closure.iter().any(|&id| nfa.states[id].accepting) { token_name.clone() } else { None },
        });
        state_map.insert(start_key.clone(), start_id);
        queue.push_back(start_closure);

        while let Some(current_nfa_states) = queue.pop_front() {
            let current_dfa_id = *state_map.get(&Self::canonical_key(&current_nfa_states)).unwrap();

            // Find all possible inputs from these states
            let mut inputs = HashSet::new();
            for &id in &current_nfa_states {
                for (input, _) in &nfa.states[id].transitions {
                    if let Some(c) = input {
                        inputs.insert(*c);
                    }
                }
                for ((start, end), _) in &nfa.states[id].range_transitions {
                    // This is tricky for ranges. We need to split ranges.
                    // For simplicity, let's assume we iterate over all relevant chars if ranges are small,
                    // or we need a better way to handle ranges in DFA construction (e.g. interval sets).
                    // For this implementation, let's just expand ranges if they are small (digits, letters)
                    // or just handle specific chars we've seen + representative chars from ranges?
                    // A robust way is to collect all endpoints and form intervals.
                    // For now, let's just be naive and assume ASCII for the example inputs.
                    for c in *start..=*end {
                        inputs.insert(c);
                    }
                }
            }

            for input in inputs {
                let mut next_nfa_states = Vec::new();
                for &id in &current_nfa_states {
                    // Direct char match
                    for (inp, next) in &nfa.states[id].transitions {
                        if let Some(c) = inp {
                            if *c == input {
                                next_nfa_states.push(next.0);
                            }
                        }
                    }
                    // Range match
                    for ((start, end), next) in &nfa.states[id].range_transitions {
                        if input >= *start && input <= *end {
                            next_nfa_states.push(next.0);
                        }
                    }
                }

                if next_nfa_states.is_empty() {
                    continue;
                }

                let next_closure = Self::epsilon_closure(nfa, next_nfa_states);
                let next_key = Self::canonical_key(&next_closure);

                let next_id = if let Some(&id) = state_map.get(&next_key) {
                    id
                } else {
                    let id = dfa_states.len();
                    let accepting = if next_closure.iter().any(|&sid| nfa.states[sid].accepting) { token_name.clone() } else { None };
                    dfa_states.push(DFAState {
                        transitions: HashMap::new(),
                        accepting,
                    });
                    state_map.insert(next_key, id);
                    queue.push_back(next_closure);
                    id
                };

                dfa_states[current_dfa_id].transitions.insert(input, next_id);
            }
        }

        DFA {
            states: dfa_states,
            start: start_id,
        }
    }

    fn epsilon_closure(nfa: &NFA, states: Vec<usize>) -> Vec<usize> {
        let mut closure = HashSet::new();
        let mut stack = states.clone();

        for &s in &states {
            closure.insert(s);
        }

        while let Some(s) = stack.pop() {
            for (input, next) in &nfa.states[s].transitions {
                if input.is_none() {
                    if !closure.contains(&next.0) {
                        closure.insert(next.0);
                        stack.push(next.0);
                    }
                }
            }
        }

        let mut result: Vec<usize> = closure.into_iter().collect();
        result.sort();
        result
    }

    fn canonical_key(states: &Vec<usize>) -> Vec<usize> {
        states.clone()
    }
}

// Helper to build the combined lexer
pub struct LexerGenerator {
    definitions: HashMap<String, RegexAST>,
    tokens: Vec<(String, RegexAST)>,
}

impl LexerGenerator {
    pub fn new() -> Self {
        Self {
            definitions: HashMap::new(),
            tokens: Vec::new(),
        }
    }

    pub fn define(&mut self, name: &str, pattern: &str) -> Result<(), String> {
        let mut parser = RegexParser::new(self.definitions.clone());
        let ast = parser.parse(pattern)?;
        self.definitions.insert(name.to_string(), ast);
        Ok(())
    }

    pub fn add_token(&mut self, name: &str, pattern: &str) -> Result<(), String> {
        let mut parser = RegexParser::new(self.definitions.clone());
        let ast = parser.parse(pattern)?;
        self.tokens.push((name.to_string(), ast));
        Ok(())
    }

    // This is a simplified version that creates a separate DFA for each token
    // In a real lexer generator, we would combine them into one NFA/DFA
    pub fn generate(self) -> CombinedDFA {
        let mut dfas = Vec::new();
        for (name, ast) in self.tokens {
            let nfa = NFA::from_ast(&ast);
            let dfa = DFA::from_nfa(&nfa, Some(name));
            dfas.push(dfa);
        }
        CombinedDFA { dfas }
    }
}

pub struct CombinedDFA {
    dfas: Vec<DFA>,
}

impl CombinedDFA {
    pub fn match_token(&self, input: &str) -> Option<(String, String)> {
        // Longest match rule
        let mut best_match: Option<(String, String)> = None;
        let mut best_len = 0;

        for dfa in &self.dfas {
            let mut current_state = dfa.start;
            let mut current_len = 0;
            let mut last_accepting_len = 0;
            let mut last_accepting_token = None;

            for c in input.chars() {
                if let Some(&next) = dfa.states[current_state].transitions.get(&c) {
                    current_state = next;
                    current_len += c.len_utf8();
                    if let Some(token) = &dfa.states[current_state].accepting {
                        last_accepting_len = current_len;
                        last_accepting_token = Some(token.clone());
                    }
                } else {
                    break;
                }
            }

            if let Some(token) = last_accepting_token {
                if last_accepting_len > best_len {
                    best_len = last_accepting_len;
                    best_match = Some((token, input[0..last_accepting_len].to_string()));
                }
            }
        }

        best_match
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_generator() {
        let mut generator = LexerGenerator::new();

        // Define patterns from user example
        generator.define("DIGIT", "[0-9]").unwrap();
        generator.define("LETTER", "[a-zA-Z_]").unwrap();

        // Add tokens
        generator.add_token("ID", "{LETTER}({LETTER}|{DIGIT})*").unwrap();
        generator.add_token("INTEGER", "{DIGIT}+").unwrap();
        // Simplified FLOAT for test
        generator.add_token("FLOAT", "{DIGIT}+\\.{DIGIT}*").unwrap();

        let lexer = generator.generate();
        let res = lexer.match_token("abc123_");
        assert!(res.is_some());
        let (token, text) = res.unwrap();
        assert_eq!(token, "ID");
        assert_eq!(text, "abc123_");

        // Test INTEGER
        let res = lexer.match_token("12345");
        assert!(res.is_some());
        let (token, text) = res.unwrap();
        assert_eq!(token, "INTEGER");
        assert_eq!(text, "12345");

        // Test FLOAT
        let res = lexer.match_token("123.456");
        assert!(res.is_some());
        let (token, text) = res.unwrap();
        assert_eq!(token, "FLOAT");
        assert_eq!(text, "123.456");

        // Test Longest Match (FLOAT vs INTEGER)
        let res = lexer.match_token("123.456");
        assert_eq!(res.unwrap().0, "FLOAT");
    }
}

