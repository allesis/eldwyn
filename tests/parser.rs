use eldwyn::parser::parser::{ParseNode, ParseTree, Parser};

#[test]
fn doesnt_halt_and_catch_fire() {
    let input = "";
    let parser = Parser::from(input);
    parser.parse();
}

#[test]
fn can_parse_single_symbols() {
    let input = "a";
    let parser = Parser::from(input);
    let actual = parser.parse();

    let expected = ParseTree {
        root: Some(ParseNode::Concatenation(vec![ParseNode::Symbol('a')])),
    };
    assert_eq!(actual, expected);
}

#[test]
fn can_parse_multiple_symbols() {
    let input = "aaaa";
    let parser = Parser::from(input);
    let actual = parser.parse();

    let expected = ParseTree {
        root: Some(ParseNode::Concatenation(vec![
            ParseNode::Symbol('a'),
            ParseNode::Symbol('a'),
            ParseNode::Symbol('a'),
            ParseNode::Symbol('a'),
        ])),
    };
    assert_eq!(actual, expected);
}
