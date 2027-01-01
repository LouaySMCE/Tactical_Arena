//! Tests ajoutés pour la recette (exo 6)
use tactical_arena::{model::*, service::Shared};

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

/// Tour composé invalide -> le déplacement est légal, mais l'assaut depuis
/// la destination traverse un rocher. Le coup entier est refusé,
/// l'état reste identique et la capacité n'est pas consommée
#[test]
fn legal_move_with_blocked_charge_is_refused() {
    let mut game = board(&[(4, 0, 0), (6, 4, 0), (0, 7, 7), (7, 7, 6)]);
    game.tiles[0][3] = Tile::Rock;
    let dest = Some(Pos::new(2, 0));
    let move_only = Action::Activate {
        unit: 4,
        to: dest,
        effect: Effect::Wait,
    };
    assert!(game.legal_actions().contains(&move_only));

    let before = game.clone();
    let charge = Action::Activate {
        unit: 4,
        to: dest,
        effect: Effect::Charge { target: 6 },
    };
    assert_eq!(game.apply_action(charge), Err(GameError::IllegalAction));
    assert_eq!(game, before);
    assert!(!game.units[4].special_used);
}

/// Concurrence -> une partie réinitialisée augmente la révision
/// Une demande IA faite avec l'ancienne révision est refusée sans rien jouer,
/// puis la demande avec la nouvelle révision est acceptée.
#[tokio::test]
async fn old_revision_is_refused_after_reset() {
    let ai = Controller::Ai {
        difficulty: Difficulty::Recruit,
        parallel: false,
    };
    let peoples = [People::Romans, People::Greeks];
    let shared = Shared::new(Game::new(1, peoples, [ai, Controller::Human]));
    shared
        .session
        .lock()
        .await
        .replace(Game::new(2, peoples, [ai, Controller::Human]));

    assert!(shared.ai_turn(0).await.is_err());
    {
        let session = shared.session.lock().await;
        assert_eq!(session.revision, 1);
        assert_eq!(session.game.ply, 0);
    }

    let view = shared.ai_turn(1).await.unwrap();
    assert_eq!(view.revision, 2);
    assert_eq!(view.game.ply, 1);
}
