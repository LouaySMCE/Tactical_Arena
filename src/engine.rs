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
    // exo 2 1)
    /// Vrai si l'unité peut être jouée ce tour
    pub fn eligible(&self, unit: &Unit) -> bool {
        unit.team == self.turn && unit.alive() && self.last[self.turn.index()] != Some(unit.id)
    }
    // Exercice 2 : BFS borné ; les unités vivantes et obstacles bloquent le chemin.
    /// Cases où l'unité peut aller ce tour (BFS limité à son déplacement).
    /// En diagonale, les deux cases sur le côté doivent aussi être libres.
    pub fn reachable(&self, unit: &Unit) -> Vec<Pos> {
        let mut result = Vec::new();
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        visited.insert(unit.pos);
        queue.push_back((unit.pos, 0));

        while let Some((pos, steps)) = queue.pop_front() {
            // L'unité a utilisé tout son déplacement.
            if steps == unit.stats.movement {
                continue;
            }
            for next in pos.neighbors() {
                if visited.contains(&next) || !self.free_for_move(unit, next) {
                    continue;
                }
                // En diagonale, on vérifie les deux cases sur le côté.
                if next.x != pos.x && next.y != pos.y {
                    let side1 = Pos::new(next.x, pos.y);
                    let side2 = Pos::new(pos.x, next.y);
                    if !self.free_for_move(unit, side1) || !self.free_for_move(unit, side2) {
                        continue;
                    }
                }
                visited.insert(next);
                queue.push_back((next, steps + 1));
                result.push(next);
            }
        }
        result
    }
    /// Case libre pour l'unité qui se déplace.
    /// Sa case de départ compte comme libre, puisqu'elle la quitte.
    fn free_for_move(&self, unit: &Unit, pos: Pos) -> bool {
        pos == unit.pos || self.free(pos)
    }
    /// Assaut : portée Chebyshev 2, bloqué par les rochers sur le segment.
    /// Assaut : vrai si aucun rocher ne touche le segment entre le centre
    /// de la case de départ et le centre de la cible (coins compris).
    pub fn charge_clear(&self, from: Pos, target: Pos) -> bool {
        // Coordonnées doublées pour rester en entiers :
        // la case (x, y) devient le carré [2x, 2x+2] et son centre (2x+1, 2y+1).
        let ax = 2 * from.x as i32 + 1;
        let ay = 2 * from.y as i32 + 1;
        let bx = 2 * target.x as i32 + 1;
        let by = 2 * target.y as i32 + 1;

        // On ne regarde que les cases du rectangle englobant.
        let (min_x, max_x) = (from.x.min(target.x), from.x.max(target.x));
        let (min_y, max_y) = (from.y.min(target.y), from.y.max(target.y));
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if self.tiles[y as usize][x as usize] == Tile::Rock
                    && segment_touches_cell(ax, ay, bx, by, x as i32, y as i32)
                {
                    return false;
                }
            }
        }
        true
    }
    // Exercice 2 : les effets sont vérifiés depuis la destination éventuelle, sans muter le jeu.
    /// Effets possibles si l'unité se trouvait sur `pos` (sans rien modifier).
    /// Les distances sont calculées depuis `pos` (portée de Chebyshev).
    pub fn effects_at(&self, u: &Unit, pos: Pos) -> Vec<Effect> {
        let mut effects = Vec::new();
        let range = u16::from(u.stats.range);

        for target in &self.units {
            // On ne vise que les ennemis vivants.
            if !target.alive() || target.team == u.team {
                continue;
            }
            let distance = pos.distance(target.pos);

            // Attaque normale.
            if distance <= range {
                effects.push(Effect::Attack { target: target.id });
            }
            // Capacités spéciales, une seule fois par partie.
            if !u.special_used {
                match u.kind {
                    Kind::Archer => {
                        if distance <= range {
                            effects.push(Effect::Volley { target: target.id });
                        }
                    }
                    Kind::Cavalry => {
                        if distance <= 2 && self.charge_clear(pos, target.pos) {
                            effects.push(Effect::Charge { target: target.id });
                        }
                    }
                    Kind::Soldier => {}
                }
            }
        }
        // La garde du soldat n'a pas de cible.
        if u.kind == Kind::Soldier && !u.special_used {
            effects.push(Effect::Guard);
        }
        effects
    }
    /// Toutes les actions légales du camp courant.
    /// C'est la seule source de coups pour la GUI et pour l'IA.
    pub fn legal_actions(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        // Partie finie : plus aucun coup.
        if self.outcome != Outcome::Playing {
            return actions;
        }
        for u in &self.units {
            if !self.eligible(u) {
                continue;
            }
            // Effet sans se déplacer.
            for effect in self.effects_at(u, u.pos) {
                actions.push(Action::Activate {
                    unit: u.id,
                    to: None,
                    effect,
                });
            }
            // Déplacement seul, puis déplacement + effet.
            for dest in self.reachable(u) {
                actions.push(Action::Activate {
                    unit: u.id,
                    to: Some(dest),
                    effect: Effect::Wait,
                });
                for effect in self.effects_at(u, dest) {
                    actions.push(Action::Activate {
                        unit: u.id,
                        to: Some(dest),
                        effect,
                    });
                }
            }
        }
        // Passer son tour est toujours possible.
        actions.push(Action::Pass);
        actions
    }
    /// Le camp gagnant ou `None` si la partie continue ou finit en nul
    pub fn winner(&self) -> Option<Team> {
        match self.outcome {
            Outcome::Won(team) => Some(team),
            _ => None,
        }
    }
    /// Joue une action après l'avoir validée
    /// En cas d'erreur, l'état du jeu reste strictement identique
    pub fn apply_action(&mut self, action: Action) -> Result<(), GameError> {
        // Partie finie : aucun coup accepté
        if self.outcome != Outcome::Playing {
            return Err(GameError::Finished);
        }
        // On valide avant de modifier quoi que ce soit
        if !self.legal_actions().contains(&action) {
            return Err(GameError::IllegalAction);
        }
        self.apply_legal(action, true);
        Ok(())
    }
    // Exercice 3 : une seule transition de tour. record=false évite le coût du journal dans l'IA.
    /// Applique une action déjà validée : déplacement, effet, puis fin du tour.
    /// `record = false` pour les simulations de l'IA (pas de journal).
    pub(crate) fn apply_legal(&mut self, action: Action, record: bool) {
        let team = self.turn;

        match action {
            Action::Pass => {
                // Passer efface le repos du camp.
                self.last[team.index()] = None;
                if record {
                    self.log
                        .push(format!("{} passent leur tour.", team.label()));
                }
            }
            Action::Activate { unit, to, effect } => {
                // L'identifiant est aussi la position dans le vecteur (voir Game::new).
                let i = unit as usize;

                // 1) Déplacement éventuel.
                if let Some(dest) = to {
                    self.units[i].pos = dest;
                }

                // 2) Effet. On copie l'attaque (un simple u8) avant de toucher
                // à la cible : on ne garde jamais deux emprunts sur le vecteur.
                let attack = self.units[i].stats.attack;
                match effect {
                    Effect::Wait => {}
                    Effect::Guard => {
                        self.units[i].shield = true;
                        self.units[i].special_used = true;
                    }
                    Effect::Attack { target } => self.hit(target, attack),
                    Effect::Volley { target } | Effect::Charge { target } => {
                        self.hit(target, attack + 1);
                        self.units[i].special_used = true;
                    }
                }

                // L'unité jouée se repose au prochain tour de son camp.
                self.last[team.index()] = Some(unit);

                if record {
                    let moved = match to {
                        Some(dest) => format!(" se déplace en ({}, {})", dest.x, dest.y),
                        None => String::new(),
                    };
                    let done = match effect {
                        Effect::Wait => String::new(),
                        Effect::Guard => " active sa garde".to_string(),
                        Effect::Attack { target } => format!(" attaque l'unité {target}"),
                        Effect::Volley { target } => {
                            format!(" lance une volée sur l'unité {target}")
                        }
                        Effect::Charge { target } => format!(" charge l'unité {target}"),
                    };
                    self.log
                        .push(format!("{} : unité {unit}{moved}{done}.", team.label()));
                }
            }
        }

        // 3) Fin du tour : victoire d'abord, puis limite de tours, puis camp suivant.
        self.ply += 1;
        let mut enemies_alive = false;
        for u in &self.units {
            if u.team != team && u.alive() {
                enemies_alive = true;
            }
        }
        if !enemies_alive {
            self.outcome = Outcome::Won(team);
            if record {
                self.log.push(format!("Victoire des {} !", team.label()));
            }
        } else if self.ply >= MAX_TURNS {
            self.outcome = Outcome::Draw;
            if record {
                self.log
                    .push("Match nul : limite de tours atteinte.".to_string());
            }
        }
        self.turn = team.other();
    }

    /// Inflige des dégâts à une unité. La garde absorbe 1 dégât, une seule fois.
    fn hit(&mut self, target: u8, damage: u8) {
        let j = target as usize;
        let mut damage = damage;
        if self.units[j].shield {
            damage = damage.saturating_sub(1);
            self.units[j].shield = false;
        }
        // Soustraction saturante : les PV ne descendent jamais sous 0.
        self.units[j].hp = self.units[j].hp.saturating_sub(damage);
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

/// Vrai si le segment (a, b) touche le carré de la case (cx, cy),
/// bords et coins compris (coordonnées doublées).
fn segment_touches_cell(ax: i32, ay: i32, bx: i32, by: i32, cx: i32, cy: i32) -> bool {
    let (left, right) = (2 * cx, 2 * cx + 2);
    let (top, bottom) = (2 * cy, 2 * cy + 2);

    // 1) Le segment doit passer dans la zone du carré, en x et en y.
    if ax.max(bx) < left || ax.min(bx) > right || ay.max(by) < top || ay.min(by) > bottom {
        return false;
    }

    // 2) Les 4 coins ne doivent pas être tous du même côté de la droite.
    let corners = [(left, top), (right, top), (left, bottom), (right, bottom)];
    let mut has_positive = false;
    let mut has_negative = false;
    for (px, py) in corners {
        let cross = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
        if cross >= 0 {
            has_positive = true;
        }
        if cross <= 0 {
            has_negative = true;
        }
    }
    has_positive && has_negative
}
