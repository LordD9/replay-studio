//! Three real 2v2 matches ended by surrender (build 1.0.8), from `Player.log` of 2026-12-18. Only their
//! telemetry and `surrendered teams` lines are kept, and every player id is replaced by a counter.
//! The outcomes are the player's own account of the games. The game wrote `win` in all three
//! `match_result` lines, so a parser that trusts that field fails here.

use dow4::*;

const LOG: &str = include_str!("fixtures/patch1_2v2_surrenders.log");

#[test]
fn reads_who_surrendered_instead_of_the_game_result() {
    let outcomes: Vec<_> = parse(LOG).into_iter().map(|m| (m.session_id, m.outcome)).collect();
    assert_eq!(
        outcomes,
        [
            ("6b257be56b1d865f5e951c09".to_owned(), Outcome::Win),
            ("6b2580c16b1d865f5e952074".to_owned(), Outcome::Loss),
            ("6b2585036b1d865f5e952441".to_owned(), Outcome::Loss),
        ]
    );
}
