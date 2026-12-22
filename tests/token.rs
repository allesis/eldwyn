use eldwyn::parser::token::{Token, Tokenizer};

#[test]
fn doesnt_halt_and_catch_fire() {
    let input = "";
    let _ = Tokenizer::from(input);
}

#[test]
fn can_tokenize_symbols() {
    let input = "a1-<;";
    let tokenizer = Tokenizer::from(input);

    let expected_tokens = vec![
        Token::Symbol('a'),
        Token::Symbol('1'),
        Token::Symbol('-'),
        Token::Symbol('<'),
        Token::Symbol(';'),
    ];

    let actual_tokens: Vec<Token> = tokenizer.collect();

    assert_eq!(actual_tokens, expected_tokens);
}

#[test]
fn can_tokenize_brackets() {
    let input = "[]";
    let tokenizer = Tokenizer::from(input);

    let expected_tokens = vec![Token::Symbol('['), Token::Symbol(']')];

    let actual_tokens: Vec<Token> = tokenizer.collect();

    assert_eq!(actual_tokens, expected_tokens);
}

#[test]
fn can_tokenize_many_brackets() {
    let input = "[[][[]][]][[";
    let tokenizer = Tokenizer::from(input);

    let expected_tokens = vec![
        Token::Symbol('['),
        Token::Symbol('['),
        Token::Symbol(']'),
        Token::Symbol('['),
        Token::Symbol('['),
        Token::Symbol(']'),
        Token::Symbol(']'),
        Token::Symbol('['),
        Token::Symbol(']'),
        Token::Symbol(']'),
        Token::Symbol('['),
        Token::Symbol('['),
    ];

    let actual_tokens: Vec<Token> = tokenizer.collect();

    assert_eq!(actual_tokens, expected_tokens);
}

#[test]
fn can_tokenize_kleene_star() {
    let input = "*";
    let tokenizer = Tokenizer::from(input);

    let expected_tokens = vec![Token::Symbol('*')];

    let actual_tokens: Vec<Token> = tokenizer.collect();

    assert_eq!(actual_tokens, expected_tokens);
}

#[test]
fn can_tokenize_man_kleene_stars() {
    let input = "******";
    let tokenizer = Tokenizer::from(input);

    let expected_tokens = vec![
        Token::Symbol('*'),
        Token::Symbol('*'),
        Token::Symbol('*'),
        Token::Symbol('*'),
        Token::Symbol('*'),
        Token::Symbol('*'),
    ];

    let actual_tokens: Vec<Token> = tokenizer.collect();

    assert_eq!(actual_tokens, expected_tokens);
}

#[test]
fn can_tokenize_mixed_symbols() {
    let input = "a[bc]*d";

    let tokenizer = Tokenizer::from(input);

    let expected_tokens = vec![
        Token::Symbol('a'),
        Token::LeftBracket,
        Token::Symbol('b'),
        Token::Symbol('c'),
        Token::RightBracket,
        Token::KleeneStar,
        Token::Symbol('d'),
    ];

    let actual_tokens: Vec<Token> = tokenizer.collect();

    assert_eq!(actual_tokens, expected_tokens);
}

#[test]
fn tokenization_maintains_order_of_tokens() {
    let input = "a[[bc][]*d";

    let tokenizer = Tokenizer::from(input);

    let expected_tokens = vec![
        Token::Symbol('a'),
        Token::LeftBracket,
        Token::LeftBracket,
        Token::Symbol('b'),
        Token::Symbol('c'),
        Token::RightBracket,
        Token::LeftBracket,
        Token::RightBracket,
        Token::KleeneStar,
        Token::Symbol('d'),
    ];

    let actual_tokens: Vec<Token> = tokenizer.collect();

    assert_eq!(actual_tokens, expected_tokens);
}
