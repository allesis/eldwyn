#[test]
fn can_tokenize() {
    use eldwyn::parser::token::{Token, Tokenizer};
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

    assert!(actual_tokens == expected_tokens);
}

#[test]
fn tokenizes_multiple_left_brackets() {
    use eldwyn::parser::token::{Token, Tokenizer};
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

    assert!(actual_tokens == expected_tokens);
}
