//! Alpha-bêta sur des tours complets. Rayon seulement à la racine.
use crate::model::*;
use rayon::prelude::*;
use std::cmp::Reverse;

pub trait Strategy: Send {
    fn analyze(&mut self, game: &Game) -> SearchReport;
    fn choose_action(&mut self, game: &Game) -> Option<Action> {
        self.analyze(game).action
    }
}
pub struct SequentialStrategy {
    pub depth: u8,
}
pub struct ParallelStrategy {
    pub depth: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchReport {
    pub action: Option<Action>,
    pub completed_depth: u8,
}

// Exo 4 : évaluation
/// Une fonction d'évaluation : score de la partie vu par le camp `root`.
pub type Evaluation = fn(&Game, Team) -> i32;

/// Score d'une victoire, bien plus grand que tout score de position.
const WIN: i32 = 1_000_000;
/// Valeur d'un point de vie restant.
const HP_VALUE: i32 = 20;
/// Une capacité encore disponible, ou une garde active.
const SPECIAL_VALUE: i32 = 10;
const SHIELD_VALUE: i32 = 12;
/// Menace : bonus par point de dégât possible, et bonus si la cible serait éliminée.
const THREAT_DAMAGE: i32 = 4;
const THREAT_KILL: i32 = 15;
/// Malus par case de distance avec l'ennemi le plus proche.
const DISTANCE_COST: i32 = 2;

/// Valeur d'une unité vivante, en plus de ses PV.
fn kind_value(kind: Kind) -> i32 {
    match kind {
        Kind::Soldier => 50,
        Kind::Archer => 70,
        Kind::Cavalry => 90,
    }
}
/// Score d'une partie terminée, ou `None` si elle continue.
/// On retire `ply` pour préférer une victoire rapide et une défaite tardive.
fn terminal_score(game: &Game, root: Team) -> Option<i32> {
    match game.outcome {
        Outcome::Playing => None,
        Outcome::Draw => Some(0),
        Outcome::Won(team) if team == root => Some(WIN - game.ply as i32),
        Outcome::Won(_) => Some(game.ply as i32 - WIN),
    }
}
/// Évaluation 1, matériel seul : unités vivantes et PV restants.
pub fn evaluate_material(game: &Game, root: Team) -> i32 {
    if let Some(score) = terminal_score(game, root) {
        return score;
    }
    let mut score = 0;
    for u in game.units.iter().filter(|u| u.alive()) {
        let value = kind_value(u.kind) + HP_VALUE * i32::from(u.hp);
        score += if u.team == root { value } else { -value };
    }
    score
}
/// Évaluation 2, utilisée par l'IA : matériel, capacités, menaces et distance.
/// Score toujours exprimé du point de vue du camp racine.
pub fn evaluate(game: &Game, root: Team) -> i32 {
    if let Some(score) = terminal_score(game, root) {
        return score;
    }
    // La différence des deux camps garantit un score opposé quand on inverse root.
    evaluate_material(game, root) + position_score(game, root) - position_score(game, root.other())
}
/// Ce que le matériel ne voit pas, pour un seul camp.
fn position_score(game: &Game, team: Team) -> i32 {
    let mut score = 0;
    for u in game.units.iter().filter(|u| u.alive() && u.team == team) {
        if !u.special_used {
            score += SPECIAL_VALUE;
        }
        if u.shield {
            score += SHIELD_VALUE;
        }
        // Une unité au repos ne menace personne au prochain tour de son camp.
        let resting = game.last[team.index()] == Some(u.id);
        let mut nearest = SIZE as i32;
        let mut best_threat = 0;
        for enemy in game.units.iter().filter(|e| e.alive() && e.team != team) {
            let distance = u.pos.distance(enemy.pos);
            nearest = nearest.min(i32::from(distance));
            if !resting {
                best_threat = best_threat.max(threat(u, enemy, distance));
            }
        }
        // Seule la meilleure menace compte : une unité n'attaque qu'une fois par tour.
        score += best_threat - DISTANCE_COST * nearest;
    }
    score
}
/// Intérêt d'attaquer `enemy` au prochain tour, déplacement compris.
/// Estimation rapide : les obstacles sur le chemin sont ignorés.
fn threat(u: &Unit, enemy: &Unit, distance: u16) -> i32 {
    let movement = u16::from(u.stats.movement);
    let mut damage = 0;
    if distance <= movement + u16::from(u.stats.range) {
        damage = u.stats.attack;
    }
    // Volée (portée normale) et assaut (distance 2) ajoutent 1 dégât.
    let special_range = match u.kind {
        Kind::Soldier => None,
        Kind::Archer => Some(u16::from(u.stats.range)),
        Kind::Cavalry => Some(2),
    };
    if let Some(range) = special_range {
        if !u.special_used && distance <= movement + range {
            damage = u.stats.attack + 1;
        }
    }
    if enemy.shield {
        damage = damage.saturating_sub(1);
    }
    let mut value = THREAT_DAMAGE * i32::from(damage.min(enemy.hp));
    if damage >= enemy.hp {
        value += THREAT_KILL;
    }
    value
}

// Exo 4 : alpha-bêta
/// Ordre de recherche : éliminations, attaques, garde, déplacements, passage.
/// Aucun coup légal n'est supprimé : l'ordre ne modifie pas le résultat exact.
fn ordered_actions(game: &Game) -> Vec<Action> {
    let mut actions = game.legal_actions();
    actions.sort_by_key(|&action| Reverse(priority(game, action)));
    actions
}
/// Plus la priorité est haute, plus le coup est essayé tôt.
fn priority(game: &Game, action: Action) -> u8 {
    let Action::Activate { unit, effect, .. } = action else {
        return 0;
    };
    let attack = game.units[unit as usize].stats.attack;
    let (target, damage) = match effect {
        Effect::Wait => return 1,
        Effect::Guard => return 2,
        Effect::Attack { target } => (target, attack),
        Effect::Volley { target } | Effect::Charge { target } => (target, attack + 1),
    };
    let enemy = &game.units[target as usize];
    if damage >= enemy.hp + u8::from(enemy.shield) {
        20
    } else {
        2 + damage
    }
}
/// Alpha-bêta exact avec l'évaluation de l'IA.
pub fn alpha_beta(game: &Game, depth: u8, root: Team, alpha: i32, beta: i32) -> i32 {
    alpha_beta_with(game, depth, root, alpha, beta, evaluate)
}
/// Même recherche avec une évaluation au choix, pour pouvoir les comparer.
pub fn alpha_beta_with(
    game: &Game,
    depth: u8,
    root: Team,
    mut alpha: i32,
    mut beta: i32,
    evaluation: Evaluation,
) -> i32 {
    if depth == 0 || game.outcome != Outcome::Playing {
        return evaluation(game, root);
    }
    let maximizing = game.turn == root;
    let mut best = if maximizing { i32::MIN } else { i32::MAX };
    for action in ordered_actions(game) {
        let next = game.simulated(action);
        let score = alpha_beta_with(&next, depth - 1, root, alpha, beta, evaluation);
        if maximizing {
            best = best.max(score);
            alpha = alpha.max(best);
        } else {
            best = best.min(score);
            beta = beta.min(best);
        }
        // L'autre camp a déjà mieux ailleurs : inutile de regarder la suite.
        if alpha >= beta {
            break;
        }
    }
    best
}
pub fn score_action(game: &Game, action: Action, depth: u8) -> i32 {
    // TODO Exercice 4 : simuler puis appeler alpha_beta à profondeur - 1.
    let _ = (game, action, depth);
    0
}
fn select(actions: Vec<Action>, scores: Vec<i32>) -> Option<Action> {
    // TODO Exercice 4 : départage déterministe par dernier maximum.
    let _ = (actions, scores);
    None
}
/// TODO Exercice 4 : évaluer toutes les branches racine à depth, sans limite de nœuds.
/// Même résultat exact dans les deux modes, départage déterministe.
pub fn search_report(game: &Game, depth: u8, parallel: bool) -> SearchReport {
    let _ = (game, depth, parallel);
    SearchReport {
        action: None,
        completed_depth: 0,
    }
}
impl Strategy for SequentialStrategy {
    fn analyze(&mut self, game: &Game) -> SearchReport {
        // TODO Exercice 4 : recherche séquentielle
        let _ = game;
        SearchReport {
            action: None,
            completed_depth: 0,
        }
    }
}
impl Strategy for ParallelStrategy {
    fn analyze(&mut self, game: &Game) -> SearchReport {
        // TODO Exercice 4 : recherche parallèle à la racine
        let _ = game;
        SearchReport {
            action: None,
            completed_depth: 0,
        }
    }
}
pub fn decide<S: Strategy + ?Sized>(strategy: &mut S, game: &Game) -> Option<Action> {
    // TODO Exercice 4 : appel via borne de trait.
    let _ = (strategy, game);
    None
}
pub fn strategy(game: &Game) -> Option<Box<dyn Strategy>> {
    // TODO Exercice 4 : sélectionner le contrôleur du camp courant, son mode et sa profondeur.
    let _ = game;
    None
}
