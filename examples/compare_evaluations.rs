//! Comparaison des deux fonctions d'évaluation : coût et qualité des coups
//! Lancement : cargo run --release --example compare_evaluations
use std::{hint::black_box, time::Instant};
use tactical_arena::{ai::*, model::*};

/// Joue une partie complète -> l'évaluation complète contre le matériel seul,
/// à la même profondeur. Renvoie le résultat final.
fn play(seed: u32, full_team: Team, depth: u8) -> Outcome {
    let mut game = Game::new(
        seed,
        [People::Romans, People::Romans],
        [Controller::Human; 2],
    );
    while game.outcome == Outcome::Playing {
        let evaluation: Evaluation = if game.turn == full_team {
            evaluate
        } else {
            evaluate_material
        };
        let action = best_action_with(&game, depth, evaluation).unwrap();
        game.apply_action(action).unwrap();
    }
    game.outcome
}

fn main() {
    let names = ["matériel seul", "complète"];
    let evaluations: [Evaluation; 2] = [evaluate_material, evaluate];
    let games: Vec<Game> = (0..4)
        .map(|seed| {
            Game::new(
                seed,
                [People::Romans, People::Romans],
                [Controller::Human; 2],
            )
        })
        .collect();

    // 1)Coût d'une évaluation de feuille
    let calls = 1_000_000;
    println!("Coût par feuille, {calls} appels sur 4 parties");
    for i in 0..2 {
        let start = Instant::now();
        for k in 0..calls {
            black_box(evaluations[i](black_box(&games[k % 4]), Team::Blue));
        }
        let ns = start.elapsed().as_nanos() / calls as u128;
        println!("  {} : {} ns par appel", names[i], ns);
    }

    // 2)Coût d'une recherche complète, même profondeur et mêmes parties
    println!("Temps de recherche sur les 4 parties (médiane de 3 essais)");
    for depth in 1..=3 {
        for i in 0..2 {
            let mut times = Vec::new();
            for _ in 0..3 {
                let start = Instant::now();
                for game in &games {
                    black_box(best_action_with(game, depth, evaluations[i]));
                }
                times.push(start.elapsed());
            }
            times.sort();
            println!("  profondeur {depth}, {} : {:?}", names[i], times[1]);
        }
    }

    // 3)Qualité -> parties complètes, chaque évaluation joue une fois chaque camp
    let depth = 2;
    let mut wins_full = 0;
    let mut wins_material = 0;
    let mut draws = 0;
    for seed in 0..10 {
        for full_team in [Team::Blue, Team::Red] {
            match play(seed, full_team, depth) {
                Outcome::Won(team) if team == full_team => wins_full += 1,
                Outcome::Won(_) => wins_material += 1,
                _ => draws += 1,
            }
        }
    }
    println!("Qualité, 20 parties à profondeur {depth}");
    println!("  complète {wins_full}, matériel seul {wins_material}, nuls {draws}");
}
