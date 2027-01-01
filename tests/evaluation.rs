//! Comparaison des deux évaluations sur des positions construites (exo 4.3)
use tactical_arena::{ai::*, model::*};

/// Carte sans obstacle où seules les unités listées sont vivantes
/// Chaque triplet donne l'identifiant de l'unité puis sa position (x, y)
fn board(alive: &[(u8, u8, u8)]) -> Game {
    let mut game = Game::new(1, [People::Romans, People::Romans], [Controller::Human; 2]);
    game.tiles = [[Tile::Grass; SIZE]; SIZE];
    for unit in &mut game.units {
        unit.hp = 0;
    }
    for &(id, x, y) in alive {
        let i = id as usize;
        game.units[i].hp = game.units[i].stats.hp;
        game.units[i].pos = Pos::new(x, y);
    }
    game
}

/// Effet du coup choisi par la recherche, pour comparer les décisions
fn chosen_effect(game: &Game, depth: u8, evaluation: Evaluation) -> Option<Effect> {
    match best_action_with(game, depth, evaluation) {
        Some(Action::Activate { effect, .. }) => Some(effect),
        _ => None,
    }
}

/// Élimination possible -> le cavalier bleu peut tuer le soldat rouge (4 PV)
/// avec un assaut à 4 dégâts, ou blesser l'archer
/// Coup attendu -> l'assaut sur le soldat, l'unité ennemie la plus précieuse
#[test]
fn both_evaluations_take_the_elimination() {
    let game = board(&[(4, 0, 0), (0, 7, 0), (6, 1, 1), (8, 2, 3), (7, 7, 7)]);
    let expected = Some(Effect::Charge { target: 6 });
    assert_eq!(chosen_effect(&game, 1, evaluate), expected);
    assert_eq!(chosen_effect(&game, 1, evaluate_material), expected);
}

/// Archer à protéger -> l'archer bleu est au repos et le cavalier rouge peut le tuer
/// Le cavalier bleu élimine la menace. L'attaque normale suffit (3 dégâts pour 2 PV)
/// L'évaluation complète garde donc l'assaut, le matériel seul le gaspille
#[test]
fn full_evaluation_keeps_the_charge() {
    let mut game = board(&[(2, 0, 0), (4, 5, 5), (10, 2, 2), (6, 7, 7)]);
    game.units[2].special_used = true;
    game.last[0] = Some(2);
    assert_eq!(
        chosen_effect(&game, 2, evaluate),
        Some(Effect::Attack { target: 10 })
    );
    assert_eq!(
        chosen_effect(&game, 2, evaluate_material),
        Some(Effect::Charge { target: 10 })
    );
}

/// Unité menacée -> le cavalier rouge peut, par un assaut à 4 dégâts, tuer l'archer
/// bleu ou le soldat bleu (4 PV). La garde sauve le soldat, l'unité la plus précieuse
/// À profondeur 2, les deux évaluations voient la riposte et choisissent la garde
#[test]
fn soldier_guards_against_the_charge() {
    let mut game = board(&[(2, 0, 0), (0, 7, 0), (10, 4, 4), (6, 7, 7)]);
    game.units[2].special_used = true;
    assert_eq!(chosen_effect(&game, 2, evaluate), Some(Effect::Guard));
    assert_eq!(
        chosen_effect(&game, 2, evaluate_material),
        Some(Effect::Guard)
    );
}

/// Cavalier bloqué : un mur de rochers le sépare du soldat rouge
/// Le moteur ne lui propose que des déplacements, mais l'estimation des menaces
/// ignore les obstacles et donne le même score que sans le mur (limite connue)
#[test]
fn threat_estimate_ignores_rocks() {
    let mut blocked = board(&[(4, 0, 3), (0, 7, 0), (6, 2, 3), (7, 7, 7)]);
    for row in &mut blocked.tiles {
        row[1] = Tile::Rock;
    }
    for action in blocked.legal_actions() {
        if let Action::Activate {
            unit: 4, effect, ..
        } = action
        {
            assert_eq!(effect, Effect::Wait);
        }
    }
    let mut open = blocked.clone();
    open.tiles = [[Tile::Grass; SIZE]; SIZE];
    assert_eq!(evaluate(&blocked, Team::Blue), evaluate(&open, Team::Blue));
}
