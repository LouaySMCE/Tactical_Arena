use crate::model::*;
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use std::collections::{HashSet, VecDeque};

// Exercice 1
/// Vrai si toutes les cases praticables sont reliées entre elles
/// (déplacements haut / bas / gauche / droite).
pub fn connected(tiles: &[[Tile; SIZE]; SIZE]) -> bool {
    // On compte les cases praticables et on en choisit une comme départ.
    let mut total = 0;
    let mut start = None;
    for y in 0..SIZE {
        for x in 0..SIZE {
            if tiles[y][x].passable() {
                total += 1;
                if start.is_none() {
                    start = Some((x, y));
                }
            }
        }
    }
    // Aucune case praticable : rien à relier.
    let start = match start {
        Some(pos) => pos,
        None => return true,
    };

    // BFS : une file pour les cases à traiter, un ensemble pour ne pas repasser dessus.
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    visited.insert(start);
    queue.push_back(start);
    while let Some((x, y)) = queue.pop_front() {
        // Les quatre voisins, en restant dans la grille.
        let mut voisins = Vec::new();
        if x > 0 {
            voisins.push((x - 1, y));
        }
        if x + 1 < SIZE {
            voisins.push((x + 1, y));
        }
        if y > 0 {
            voisins.push((x, y - 1));
        }
        if y + 1 < SIZE {
            voisins.push((x, y + 1));
        }

        for (nx, ny) in voisins {
            if tiles[ny][nx].passable() && !visited.contains(&(nx, ny)) {
                visited.insert((nx, ny));
                queue.push_back((nx, ny));
            }
        }
    }
    // Connexe si on a atteint toutes les cases praticables.
    visited.len() == total
}
/// Génère une carte reproductible depuis une graine : 4 rochers et 4 forêts,
/// le reste en herbe. On recommence tant que la carte n'est pas connexe.
pub fn generate_map(seed: u32) -> [[Tile; SIZE]; SIZE] {
    let mut rng = StdRng::seed_from_u64(u64::from(seed));
    loop {
        let mut tiles = [[Tile::Grass; SIZE]; SIZE];
        // Toutes les cases, puis on mélange.
        let mut cells = Vec::new();
        for y in 0..SIZE {
            for x in 0..SIZE {
                cells.push((x, y));
            }
        }
        cells.shuffle(&mut rng);
        // Les 4 premières en rochers, les 4 suivantes en forêts.
        for &(x, y) in &cells[0..4] {
            tiles[y][x] = Tile::Rock;
        }
        for &(x, y) in &cells[4..8] {
            tiles[y][x] = Tile::Forest;
        }
        // On garde la carte seulement si tout reste relié.
        if connected(&tiles) {
            return tiles;
        }
    }
}
impl Game {
    pub fn new(seed: u32, peoples: [People; 2], controllers: [Controller; 2]) -> Self {
        let tiles = generate_map(seed);
        let mut units = Vec::new();
        let mut spawn_rng = StdRng::seed_from_u64(u64::from(seed) ^ 0xA7E9_513C_6B82_D40F);
        // exercice 1 : remplacer cette disposition provisoire par un tirage
        // global sans remise sur toutes les cases praticables, avec spawn_rng.
        // Toutes les cases praticables, mélangées avec la graine de la partie.
        let mut positions = Vec::new();
        for y in 0..SIZE as u8 {
            for x in 0..SIZE as u8 {
                let p = Pos::new(x, y);
                if tiles[p.y as usize][p.x as usize].passable() {
                    positions.push(p);
                }
            }
        }
        positions.shuffle(&mut spawn_rng);
        let _ = &mut spawn_rng;
        for team in [Team::Blue, Team::Red] {
            for (i, &kind) in Kind::ALL.iter().enumerate() {
                let stats = peoples[team.index()].stats(kind);
                for copy in 0..2 {
                    let id = (team.index() * 6 + 2 * i + copy) as u8;
                    units.push(Unit {
                        id,
                        team,
                        kind,
                        pos: positions[units.len()],
                        stats,
                        hp: stats.hp,
                        special_used: false,
                        shield: false,
                    });
                }
            }
        }
        Self {
            seed,
            peoples,
            controllers,
            tiles,
            units,
            turn: Team::Blue,
            last: [None; 2],
            ply: 0,
            outcome: Outcome::Playing,
            log: vec!["La bataille commence. Aux Bleus de jouer.".into()],
        }
    }
    pub fn unit(&self, id: u8) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id && u.alive())
    }
    pub fn occupant(&self, p: Pos) -> Option<&Unit> {
        self.units.iter().find(|u| u.alive() && u.pos == p)
    }
    pub fn free(&self, p: Pos) -> bool {
        p.valid() && self.tiles[p.y as usize][p.x as usize].passable() && self.occupant(p).is_none()
    }
    pub fn eligible(&self, unit: &Unit) -> bool {
        // TODO Exercice 2 : appartenance, vie et repos.
        let _ = unit;
        false
    }
    // Exercice 2 : BFS borné ; les unités vivantes et obstacles bloquent le chemin.
    pub fn reachable(&self, unit: &Unit) -> Vec<Pos> {
        // TODO Exercice 2 : BFS borné à 8 voisins ; contrôler les deux cases latérales en diagonale.
        let _ = unit;
        Vec::new()
    }
    /// Assaut : portée Chebyshev 2, bloqué par les rochers sur le segment.
    pub fn charge_clear(&self, from: Pos, target: Pos) -> bool {
        // TODO Exercice 2 : contrôler les cases intermédiaires, y compris les coins.
        let _ = (from, target);
        false
    }
    // Exercice 2 : les effets sont vérifiés depuis la destination éventuelle, sans muter le jeu.
    pub fn effects_at(&self, u: &Unit, pos: Pos) -> Vec<Effect> {
        // TODO Exercice 2 : attaques et capacités depuis pos, sans mutation ; utiliser charge_clear.
        let _ = (u, pos);
        Vec::new()
    }
    pub fn legal_actions(&self) -> Vec<Action> {
        // TODO Exercice 2 : combiner destination et effet, plus Pass.
        Vec::new()
    }
    pub fn winner(&self) -> Option<Team> {
        // TODO Exercice 3 : convertir Outcome en Option.
        None
    }
    pub fn apply_action(&mut self, action: Action) -> Result<(), GameError> {
        // TODO Exercice 3 : validation atomique avant mutation.
        let _ = action;
        Err(GameError::Incomplete)
    }
    // Exercice 3 : une seule transition de tour. record=false évite le coût du journal dans l'IA.
    pub(crate) fn apply_legal(&mut self, action: Action, record: bool) {
        // TODO Exercice 3 : mouvement puis effet, repos, victoire/nul, tour.
        // Ne pas produire de journal quand record=false (simulation IA).
        let _ = (action, record);
    }
    /// Simulation sans historique : l'action doit provenir de legal_actions.
    pub(crate) fn simulated(&self, action: Action) -> Self {
        let mut next = Self {
            log: Vec::new(),
            ..self.clone()
        };
        next.apply_legal(action, false);
        next
    }
}
