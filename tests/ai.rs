//! Tests de l'évaluation et de l'alpha-bêta (issue #6).
use tactical_arena::{ai::*, model::*};

fn new_game(seed: u32) -> Game {
    Game::new(
        seed,
        [People::Romans, People::Persians],
        [Controller::Human; 2],
    )
}
/// Joue quelques coups variés mais reproductibles, pour obtenir un milieu de partie.
fn after_turns(seed: u32, turns: usize) -> Game {
    let mut game = new_game(seed);
    for i in 0..turns {
        let actions = game.legal_actions();
        if actions.is_empty() {
            break;
        }
        let choice = (seed as usize * 31 + i * 17) % actions.len();
        game.apply_action(actions[choice]).unwrap();
    }
    game
}
/// Référence sans élagage.
fn minimax(game: &Game, depth: u8, root: Team, evaluation: Evaluation) -> i32 {
    if depth == 0 || game.outcome != Outcome::Playing {
        return evaluation(game, root);
    }
    let scores = game.legal_actions().into_iter().map(|action| {
        let mut next = game.clone();
        next.apply_action(action).unwrap();
        minimax(&next, depth - 1, root, evaluation)
    });
    if game.turn == root {
        scores.max().unwrap()
    } else {
        scores.min().unwrap()
    }
}

#[test]
fn both_evaluations_are_symmetric() {
    for seed in 0..50 {
        let game = after_turns(seed, 12);
        for evaluation in [evaluate, evaluate_material] {
            assert_eq!(evaluation(&game, Team::Blue), -evaluation(&game, Team::Red));
        }
    }
}
#[test]
fn victory_dominates_and_fast_victory_is_better() {
    let mut game = new_game(1);
    let playing = evaluate(&game, Team::Blue);
    game.outcome = Outcome::Won(Team::Blue);
    game.ply = MAX_TURNS;
    let slow = evaluate(&game, Team::Blue);
    game.ply = 5;
    let fast = evaluate(&game, Team::Blue);
    assert!(fast > slow && slow > 1000 * playing.abs());
}
#[test]
fn alpha_beta_matches_minimax_on_full_boards() {
    for seed in 0..3 {
        let game = after_turns(seed, 6);
        for evaluation in [evaluate, evaluate_material] {
            let pruned = alpha_beta_with(&game, 2, game.turn, i32::MIN, i32::MAX, evaluation);
            assert_eq!(pruned, minimax(&game, 2, game.turn, evaluation));
        }
    }
}
/// Un cavalier rouge proche d'un archer bleu : le matériel est identique,
/// seule l'évaluation complète voit le danger.
#[test]
fn full_evaluation_sees_a_threatened_archer() {
    let mut safe = new_game(1);
    safe.tiles = [[Tile::Grass; SIZE]; SIZE];
    for u in &mut safe.units {
        if u.id != 2 && u.id != 10 {
            u.hp = 0;
        }
    }
    safe.units[2].pos = Pos::new(0, 0);
    safe.units[10].pos = Pos::new(7, 7);
    let mut threatened = safe.clone();
    // Distance 4 : hors de portée de l'archer immobile, à portée d'assaut du cavalier.
    threatened.units[10].pos = Pos::new(4, 4);
    threatened.units[2].special_used = true;
    safe.units[2].special_used = true;
    threatened.last[0] = Some(2);
    safe.last[0] = Some(2);
    assert_eq!(
        evaluate_material(&safe, Team::Blue),
        evaluate_material(&threatened, Team::Blue)
    );
    assert!(evaluate(&threatened, Team::Blue) < evaluate(&safe, Team::Blue));
}
#[test]
fn finished_game_is_evaluated_without_search() {
    let mut game = new_game(1);
    game.outcome = Outcome::Draw;
    let score = alpha_beta(&game, 6, Team::Blue, i32::MIN, i32::MAX);
    assert_eq!(score, 0);
}
